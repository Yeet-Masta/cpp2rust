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
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_0: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = duration_cast_0 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_1: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_1 = duration_cast_1 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1000000000__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
        return (*this).count_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000000000__> {
        let this = (this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1000000000__);
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        return {
            temporary!(__tmp_2: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_2 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_3: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_3 = duration_cast_2 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_4: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_4 = duration_cast_3 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_5: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = duration_cast_4 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1000__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
        return (*this).count_;
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1000__ {
        return {
            temporary!(__tmp_6: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_6 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = (count.as_ptr() as *const i32);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_7: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_7 = duration_cast_5 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_8: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_8 = duration_cast_6 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_5(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_9: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_9 = duration_cast_7 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
        return (*this).count_;
    }
    pub unsafe fn operator_inc_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1__> {
        let this = (this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1__);
        (*this).count_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_10: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_10 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
    pub unsafe fn min() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_11: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_11 = std_chrono_duration_values_long_::min()
                    )),
                );
                __v
            }
        };
    }
    pub unsafe fn max() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_12: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_12 = std_chrono_duration_values_long_::max()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = (count.as_ptr() as *const i32);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_13: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_13 = duration_cast_8 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_60__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__);
        return (*this).count_;
    }
    pub unsafe fn operator_rem_assign_18_long(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_60__1__> {
        let this = (this.as_ptr() as *mut std_chrono_duration_long__std_ratio_60__1__);
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__);
        (*this).count_ %= (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = (count.as_ptr() as *const i32);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_3600__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
        return (*this).count_;
    }
}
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_86400__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        return (*this).count_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_86400__1__> {
        let this = (this.as_ptr() as *mut std_chrono_duration_long__std_ratio_86400__1__);
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_86400__1__ {
        return {
            temporary!(__tmp_14: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_14 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = (count.as_ptr() as *const i32);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_31556952__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = (count.as_ptr() as *const i32);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_2629746__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
        return (*this).count_;
    }
}
impl std_chrono_duration_long_double__std_ratio_1__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<f64>>) {
        let count = (count.as_ptr() as *const f64);
        (&raw mut (*this).count_).write(((*count) as f64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long_double__std_ratio_1__1__ {
    count_: f64,
}
impl std_chrono_duration_long_double__std_ratio_1__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long_double__std_ratio_1__1__);
        return (*this).count_;
    }
}
impl std_chrono_duration_double__std_ratio_1__1000__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<f64>>) {
        let count = (count.as_ptr() as *const f64);
        (&raw mut (*this).count_).write(((*count) as f64));
    }
}
impl std_chrono_duration_double__std_ratio_1__1000__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long_double__std_ratio_1__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long_double__std_ratio_1__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_15: std_chrono_duration_double__std_ratio_1__1000__ = ZeroInitialization::zero_init());std_chrono_duration_double__std_ratio_1__1000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_15 = duration_cast_9 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_double__std_ratio_1__1000__ {
    count_: f64,
}
impl std_chrono_duration_double__std_ratio_1__1000__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const std_chrono_duration_double__std_ratio_1__1000__);
        return (*this).count_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__ ); (&raw mut (*this).since_epoch_).write(( * d ) ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = (this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ ); return ( * this ) . since_epoch_ ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).since_epoch_).write(std_chrono_duration_long__std_ratio_1__1__::zero());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
        (&raw mut (*this).since_epoch_).write((*d));
    }
    pub unsafe fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1__ {
        let this = (this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ );
        return (*this).since_epoch_;
    }
    pub unsafe fn min()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_16: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_16 = std_chrono_duration_long__std_ratio_1__1__::min ( ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn max()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_17: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_17 = std_chrono_duration_long__std_ratio_1__1__::max ( ) ) )) ;
                __v
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    since_epoch_: std_chrono_duration_long__std_ratio_86400__1__,
}
impl
    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).since_epoch_)
            .write(std_chrono_duration_long__std_ratio_86400__1__::zero());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        (&raw mut (*this).since_epoch_).write((*d));
    }
    pub unsafe fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_86400__1__ {
        let this = (this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ );
        return (*this).since_epoch_;
    }    pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__ >>, ) -> LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >{
        let this = (this.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ );
        let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        std_chrono_duration_long__std_ratio_86400__1__::operator_add_assign(
            LvalueRef::bind(&raw mut (*this).since_epoch_),
            LvalueRef::bind(d),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
{
    since_epoch_: std_chrono_duration_long__std_ratio_86400__1__,
}
impl std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        (&raw mut (*this).since_epoch_).write((*d));
    }
    pub unsafe fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_86400__1__ {
        let this = (this.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ );
        return (*this).since_epoch_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_values_long_ {
    __empty: u8,
}
impl std_chrono_duration_values_long_ {
    pub unsafe fn zero() -> i64 {
        return 0_i64;
    }
    pub unsafe fn max() -> i64 {
        return <i64>::MAX;
    }
    pub unsafe fn min() -> i64 {
        return (-9223372036854775808 as i64);
    }
}
pub unsafe fn duration_cast_10(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_18: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_18 = (if ((1000000000 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64))
                    } else {
                        if ((1 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1000000000 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((1000000000 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_0(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    return {
        temporary!(__tmp_19: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_19 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1000000000 as i64) as i64))
                    } else {
                        if ((1000000000 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1000000000 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_8(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
    return {
        temporary!(__tmp_20: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_20 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60 as i64) as i64))
                    } else {
                        if ((60 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_3600__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((60 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_5(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__);
    return {
        temporary!(__tmp_21: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_21 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60 as i64) as i64))
                    } else {
                        if ((60 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((60 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_6(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
    return {
        temporary!(__tmp_22: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_22 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((86400 as i64) as i64))
                    } else {
                        if ((86400 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((86400 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_11(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    return {
        temporary!(__tmp_23: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_23 = (if ((86400 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64))
                    } else {
                        if ((1 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((86400 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((86400 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_7(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
    return {
        temporary!(__tmp_24: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_24 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((3600 as i64) as i64))
                    } else {
                        if ((3600 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_3600__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((3600 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_2(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    return {
        temporary!(__tmp_25: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_25 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1000 as i64) as i64))
                    } else {
                        if ((1000 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1000 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_12(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_3600__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_26: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_3600__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_26 = (if ((3600000 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64))
                    } else {
                        if ((1 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((3600000 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((3600000 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_3(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
    return {
        temporary!(__tmp_27: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_27 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((3600000 as i64) as i64))
                    } else {
                        if ((3600000 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_3600__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((3600000 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_13(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_28: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_28 = (if ((60000 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64))
                    } else {
                        if ((1 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((60000 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((60000 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_4(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__);
    return {
        temporary!(__tmp_29: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_29 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60000 as i64) as i64))
                    } else {
                        if ((60000 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((60000 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_14(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_30: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_30 = (if ((1000 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64))
                    } else {
                        if ((1 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1000 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((1000 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_15(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_31: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_31 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64))
                    } else {
                        if ((1 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_1(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
    return {
        temporary!(__tmp_32: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_32 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((3600000000000 as i64) as i64))
                    } else {
                        if ((3600000000000 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_3600__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((3600000000000 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_9(
    d: LvalueRef<Const<std_chrono_duration_long_double__std_ratio_1__1__>>,
) -> std_chrono_duration_double__std_ratio_1__1000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long_double__std_ratio_1__1__);
    return {
        temporary!(__tmp_33: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_double__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_double__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_33 = if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long_double__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as f64)
                            * ((1000 as i64) as f64))
                    } else {
                        if ((1000 as i64) == (1_i64)) {
                            ((std_chrono_duration_long_double__std_ratio_1__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as f64)
                                / ((1 as i64) as f64))
                        } else {
                            (((std_chrono_duration_long_double__std_ratio_1__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as f64)
                                * ((1000 as i64) as f64))
                                / ((1 as i64) as f64))
                        }
                    }
                )),
            );
            __v
        }
    };
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_3600__1__ {}
impl std_chrono_duration_long__std_ratio_3600__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_31556952__1__ {}
impl std_chrono_duration_long__std_ratio_31556952__1__ {}
impl std_chrono_duration_long__std_ratio_2629746__1__ {}
impl std_chrono_duration_long__std_ratio_2629746__1__ {}
impl std_chrono_duration_long_double__std_ratio_1__1__ {}
impl std_chrono_duration_double__std_ratio_1__1000__ {}
impl std_chrono_duration_double__std_ratio_1__1000__ {}
pub unsafe fn operator_add_16(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
    return {
        temporary!(__tmp_35: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_36: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_34: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_34 = ((std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_35 = (*a))))),
                    )) + (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_36 = (*b))))),
                    )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_17(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_38: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_39: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_37: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_37 =
                        ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_38,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                                    &raw mut __tmp_38,
                                    LvalueRef::bind(a)
                                )
                            )))
                        ),)) + (std_chrono_duration_long__std_ratio_1__1000__::count(
                            LvalueRef::bind(&(*(temporary!(__tmp_39 = (*b))))),
                        )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_18(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
    return {
        temporary!(__tmp_41: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_42: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_40: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_40 = ( ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_41 = ( * a ) ) ) ) ) , ) ) + ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_42, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_3(&raw mut __tmp_42, LvalueRef::bind(b )) ) ) ) ) , ) ) ) ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_add_19(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_44: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_45: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_43: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_43 = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_44 = (*a))))),
                    )) + (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_45 = (*b))))),
                    )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_20(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
    return {
        temporary!(__tmp_47: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_48: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_46: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_46 = ((std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_47 = (*a))))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_48,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_3(
                                    &raw mut __tmp_48,
                                    LvalueRef::bind(b)
                                )
                            )))
                        ),
                    )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_21(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__);
    return {
        temporary!(__tmp_50: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_51: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_49: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_49 = ((std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_50 = (*a))))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_51,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_4(
                                    &raw mut __tmp_51,
                                    LvalueRef::bind(b)
                                )
                            )))
                        ),
                    )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_22(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    return {
        temporary!(__tmp_53: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_54: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_52: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_52 = ((std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_53 = (*a))))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_54,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                                    &raw mut __tmp_54,
                                    LvalueRef::bind(b)
                                )
                            )))
                        ),
                    )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_23(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_56: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_57: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_55: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_55 =
                        ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_56,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                                    &raw mut __tmp_56,
                                    LvalueRef::bind(a)
                                )
                            )))
                        ),)) - (std_chrono_duration_long__std_ratio_1__1000__::count(
                            LvalueRef::bind(&(*(temporary!(__tmp_57 = (*b))))),
                        )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_eq_24(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_58: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_59: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_58 = (*a)))),
        ))) == (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_59 = (*b)))),
        ))))
    };
}
pub unsafe fn operator_cmp_25(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_60: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_61: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_60 = (*a)))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_61 = (*b)))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_26(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    return {
        temporary!(__tmp_62: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_63: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_62,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                        &raw mut __tmp_62,
                        LvalueRef::bind(a)
                    )
                ))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_63 = (*b)))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_27(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_64: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_65: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_64 = (*a)))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_65 = (*b)))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_28(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_66: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_67: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_66,
                    std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                        &raw mut __tmp_66,
                        LvalueRef::bind(a)
                    )
                ))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_67 = (*b)))),
            ))),
        ))
    };
}
pub unsafe fn floor_29(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    let mut t: std_chrono_duration_long__std_ratio_86400__1__ =
        duration_cast_11(LvalueRef::bind(d));
    if libcc2rs::is_gt(
        ({
            let _a: *const std_chrono_duration_long__std_ratio_86400__1__ = &t;
            operator_cmp_26(LvalueRef::bind(_a), LvalueRef::bind(d))
        }),
    ) {
        return {
            temporary!(__tmp_68: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_68 = ((std_chrono_duration_long__std_ratio_86400__1__::count(
                            LvalueRef::bind(&raw const t),
                        )) - (1_i64))
                    )),
                );
                __v
            }
        };
    }
    return t;
}
pub unsafe fn floor_30(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    let mut t: std_chrono_duration_long__std_ratio_1__1__ = duration_cast_14(LvalueRef::bind(d));
    if libcc2rs::is_gt(
        ({
            let _a: *const std_chrono_duration_long__std_ratio_1__1__ = &t;
            operator_cmp_28(LvalueRef::bind(_a), LvalueRef::bind(d))
        }),
    ) {
        return {
            temporary!(__tmp_69: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_69 = ((std_chrono_duration_long__std_ratio_1__1__::count(
                            LvalueRef::bind(&raw const t),
                        )) - (1_i64))
                    )),
                );
                __v
            }
        };
    }
    return t;
}
pub unsafe fn round_31(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    let mut below: std_chrono_duration_long__std_ratio_1__1__ = floor_30(LvalueRef::bind(d));
    object!(
        above,
        (std_chrono_duration_long__std_ratio_1__1__),
        |above| {
            temporary!(__tmp_70: i64 = ZeroInitialization::zero_init());
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                above,
                LvalueRef::bind(temporary!(
                    __tmp_70 = ((std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&raw const below),
                    )) + (1_i64))
                )),
            )
        }
    );
    let mut to_below: std_chrono_duration_long__std_ratio_1__1000__ = ({
        let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = d;
        operator_sub_22(LvalueRef::bind(_a), LvalueRef::bind(&below))
    });
    let mut to_above: std_chrono_duration_long__std_ratio_1__1000__ = ({
        let _a: *const std_chrono_duration_long__std_ratio_1__1__ = &above;
        operator_sub_23(LvalueRef::bind(_a), LvalueRef::bind(d))
    });
    if ({
        let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = &to_below;
        operator_eq_24(LvalueRef::bind(_a), LvalueRef::bind(&to_above))
    }) {
        return if (((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
            &raw const below,
        ))) % (2_i64))
            == (0_i64))
        {
            below
        } else {
            above
        };
    }
    return if libcc2rs::is_lt(
        ({
            let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = &to_below;
            operator_cmp_27(LvalueRef::bind(_a), LvalueRef::bind(&to_above))
        }),
    ) {
        below
    } else {
        above
    };
}
pub unsafe fn abs_32(
    mut d: std_chrono_duration_long__std_ratio_1__1000__,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    return {
        temporary!(__tmp_72: i64 = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_71: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
            libcc2rs::is_gteq(
                ({
                    let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = &d;
                    temporary!(__tmp_71 = std_chrono_duration_long__std_ratio_1__1000__::zero());
                    operator_cmp_27(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_71))
                }),
            )
        } {
            d
        } else {
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_72 = -std_chrono_duration_long__std_ratio_1__1000__::count(
                            LvalueRef::bind(&raw const d),
                        )
                    )),
                );
                __v
            }
        }
    };
}
pub unsafe fn floor_33(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t = (t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ );
    return {
        temporary!(__tmp_74: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_73: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_73 = ( { temporary!(__tmp_74 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); floor_29 ( LvalueRef ::bind ( & mut __tmp_74 ) , ) } ) ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_add_34(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t = (t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ );
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
    return {
        temporary!(__tmp_76: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_75: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_75 = ( { temporary!(__tmp_76 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_16 ( LvalueRef ::bind ( & mut __tmp_76 ) , LvalueRef ::bind ( d ) , ) } ) ) )) ;
            __v
        }
    };
}pub unsafe fn operator_add_35 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__ >>, ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = (t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
    return {
        temporary!(__tmp_78: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_77: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_77 = ( { temporary!(__tmp_78 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_18 ( LvalueRef ::bind ( & mut __tmp_78 ) , LvalueRef ::bind ( d ) , ) } ) ) )) ;
            __v
        }
    };
}pub unsafe fn operator_add_36 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = (t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_80: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_79: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_79 = ( { temporary!(__tmp_80 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_19 ( LvalueRef ::bind ( & mut __tmp_80 ) , LvalueRef ::bind ( d ) , ) } ) ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_cmp_37(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    let b = (b.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    return {
        temporary!(__tmp_81: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_82: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_81 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_82 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_cmp_25(
                LvalueRef::bind(&mut __tmp_81),
                LvalueRef::bind(&mut __tmp_82),
            )
        })
    };
}
pub unsafe fn __read_clock_38(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let mut time: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime((id), (&mut time as *mut ::libc::timespec));
    return {
        temporary!(__tmp_83: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_83 = (((time.tv_sec as i64) * (1000000000_i64)) + (time.tv_nsec))
                )),
            );
            __v
        }
    };
}
pub static mut is_steady_39: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_system_clock {
    __empty: u8,
}
impl std_chrono_system_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_84: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_84 = __read_clock_38 ( libc::CLOCK_REALTIME , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t = (t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
        return {
            temporary!(__tmp_86: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_85: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_85 = ({
                        temporary!(__tmp_86 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) );
                        duration_cast_10(LvalueRef::bind(&mut __tmp_86))
                    })
                ))),
            )) as ::libc::time_t)
        };
    }    pub unsafe fn from_time_t ( mut t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_88: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_87: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_87, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_87, LvalueRef::bind(temporary!(__tmp_88, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_88, LvalueRef::bind(& *(&raw const t ).cast::<i64>() )) ) )) ) )) ;
                __v
            }
        };
    }
}
pub unsafe fn operator_literal_h_40(mut n: u64) -> std_chrono_duration_long__std_ratio_3600__1__ {
    return {
        temporary!(__tmp_89: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_3600__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_89 = (n as i64))),
            );
            __v
        }
    };
}
pub unsafe fn operator_literal_min_41(mut n: u64) -> std_chrono_duration_long__std_ratio_60__1__ {
    return {
        temporary!(__tmp_90: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_90 = (n as i64))),
            );
            __v
        }
    };
}
pub unsafe fn operator_literal_s_42(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1__ {
    return {
        temporary!(__tmp_91: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_91 = (n as i64))),
            );
            __v
        }
    };
}
pub unsafe fn operator_literal_s_43(
    mut n: f64,
) -> std_chrono_duration_long_double__std_ratio_1__1__ {
    return {
        let mut __v: std_chrono_duration_long_double__std_ratio_1__1__ =
            ZeroInitialization::zero_init();
        std_chrono_duration_long_double__std_ratio_1__1__::constructor_3_1(
            &raw mut __v,
            LvalueRef::bind(&n),
        );
        __v
    };
}
pub unsafe fn operator_literal_ms_44(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1000__ {
    return {
        temporary!(__tmp_92: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_92 = (n as i64))),
            );
            __v
        }
    };
}
pub unsafe fn operator_literal_ns_45(
    mut n: u64,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    return {
        temporary!(__tmp_93: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_93 = (n as i64))),
            );
            __v
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_46 {
    pub __low: u32,
    pub __high: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union __atomic_wide_counter {
    pub __value64: u64,
    pub __value32: anon_46,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_mutex_s {
    pub __lock: i32,
    pub __count: u32,
    pub __owner: i32,
    pub __nusers: u32,
    pub __kind: i32,
    pub __spins: i16,
    pub __elision: i16,
    pub __list: __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_cond_s {
    pub __wseq: __atomic_wide_counter,
    pub __g1_start: __atomic_wide_counter,
    pub __g_refs: [u32; 2],
    pub __g_size: [u32; 2],
    pub __g1_orig_size: u32,
    pub __wrefs: u32,
    pub __g_signals: [u32; 2],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_local_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_last_spec {
    __empty: u8,
}
pub static mut last_47: libcc2rs::LazyStatic<std_chrono_last_spec> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_chrono_last_spec>::default() });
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
    pub unsafe fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = (this.as_ptr() as *mut std_chrono_day);
        return LvalueRef::bind({
            temporary!(__tmp_95: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_94: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_94,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_94,
                        LvalueRef::bind(temporary!(__tmp_95 = 1))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_94),
                )
            })
            .as_ptr() as *mut std_chrono_day))
        });
    }
    pub unsafe fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = (this.as_ptr() as *mut std_chrono_day);
        return LvalueRef::bind({
            temporary!(__tmp_97: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_96: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_96,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_96,
                        LvalueRef::bind(temporary!(__tmp_97 = 1))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_96),
                )
            })
            .as_ptr() as *mut std_chrono_day))
        });
    }
    pub unsafe fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = (this.as_ptr() as *mut std_chrono_day);
        let mut old: std_chrono_day = (*this);
        {
            temporary!(__tmp_99: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_98: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_98,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_98,
                        LvalueRef::bind(temporary!(__tmp_99 = 1))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_98),
                )
            })
        };
        return old;
    }
    pub unsafe fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = (this.as_ptr() as *mut std_chrono_day);
        let mut old: std_chrono_day = (*this);
        {
            temporary!(__tmp_101: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_100: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_100,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_100,
                        LvalueRef::bind(temporary!(__tmp_101 = 1))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_100),
                )
            })
        };
        return old;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_month {
    value_: u8,
}
impl std_chrono_month {
    pub unsafe fn constructor_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).value_).write((value as u8));
    }
    pub unsafe fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = (this.as_ptr() as *const std_chrono_month);
        return ((*this).value_ as u32);
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_chrono_month);
        return (((*this).value_ as i32) >= (1)) && (((*this).value_ as i32) <= (12));
    }
    pub unsafe fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = (this.as_ptr() as *mut std_chrono_month);
        return LvalueRef::bind({
            temporary!(__tmp_103: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_102: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_102,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_102,
                        LvalueRef::bind(temporary!(__tmp_103 = 1))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_102),
                )
            })
            .as_ptr() as *mut std_chrono_month))
        });
    }
    pub unsafe fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = (this.as_ptr() as *mut std_chrono_month);
        return LvalueRef::bind({
            temporary!(__tmp_105: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_104: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_104,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_104,
                        LvalueRef::bind(temporary!(__tmp_105 = 1))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_104),
                )
            })
            .as_ptr() as *mut std_chrono_month))
        });
    }
    pub unsafe fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = (this.as_ptr() as *mut std_chrono_month);
        let mut old: std_chrono_month = (*this);
        {
            temporary!(__tmp_107: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_106: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_106,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_106,
                        LvalueRef::bind(temporary!(__tmp_107 = 1))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_106),
                )
            })
        };
        return old;
    }
    pub unsafe fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = (this.as_ptr() as *mut std_chrono_month);
        let mut old: std_chrono_month = (*this);
        {
            temporary!(__tmp_109: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_108: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_108,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_108,
                        LvalueRef::bind(temporary!(__tmp_109 = 1))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_108),
                )
            })
        };
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_month> {
        let this = (this.as_ptr() as *mut std_chrono_month);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
        (*this).value_ = std_chrono_month::__add(
            ((*this).value_ as u32),
            std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                &raw const (*n),
            )),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_month> {
        let this = (this.as_ptr() as *mut std_chrono_month);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
        (*this).value_ = std_chrono_month::__add(
            ((*this).value_ as u32),
            -std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                &raw const (*n),
            )),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_chrono_month);
        let other = (other.as_ptr() as *const std_chrono_month);
        return (((*this).value_ as i32) == ((*other).value_ as i32));
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_chrono_month);
        let other = (other.as_ptr() as *const std_chrono_month);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).value_ as i32),
            &((*other).value_ as i32),
        ));
    }
    unsafe fn __add(mut value: u32, mut n: i64) -> u8 {
        let mut month: i64 = ((((value as i64) + (n)) - (1_i64)) % (12_i64));
        return (((if ((month) < (0_i64)) {
            ((month) + (12_i64))
        } else {
            month
        }) + (1_i64)) as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_year {
    value_: i16,
}
impl std_chrono_year {
    pub unsafe fn constructor_2(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value_).write((value as i16));
    }
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_chrono_year);
        return ((*this).value_ as i32);
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_chrono_year);
        return (((*this).value_ as i32) != (-32768_i32));
    }
    pub unsafe fn operator_pos(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = (this.as_ptr() as *const std_chrono_year);
        return (*this);
    }
    pub unsafe fn operator_neg(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = (this.as_ptr() as *const std_chrono_year);
        return {
            let mut __v: std_chrono_year = ZeroInitialization::zero_init();
            std_chrono_year::constructor_2(&raw mut __v, -((*this).value_ as i32));
            __v
        };
    }
    pub unsafe fn is_leap(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_chrono_year);
        return ((((*this).value_ as i32) % (4)) == (0))
            && (((((*this).value_ as i32) % (100)) != (0))
                || ((((*this).value_ as i32) % (400)) == (0)));
    }
    pub unsafe fn min() -> std_chrono_year {
        return {
            let mut __v: std_chrono_year = ZeroInitialization::zero_init();
            std_chrono_year::constructor_2(&raw mut __v, -32767_i32);
            __v
        };
    }
    pub unsafe fn max() -> std_chrono_year {
        return {
            let mut __v: std_chrono_year = ZeroInitialization::zero_init();
            std_chrono_year::constructor_2(&raw mut __v, 32767);
            __v
        };
    }
    pub unsafe fn operator_inc_10(this: LvalueRef<Self>) -> LvalueRef<std_chrono_year> {
        let this = (this.as_ptr() as *mut std_chrono_year);
        return LvalueRef::bind({
            temporary!(__tmp_111: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_110: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_110,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_110,
                        LvalueRef::bind(temporary!(__tmp_111 = 1))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_110),
                )
            })
            .as_ptr() as *mut std_chrono_year))
        });
    }
    pub unsafe fn operator_dec_11(this: LvalueRef<Self>) -> LvalueRef<std_chrono_year> {
        let this = (this.as_ptr() as *mut std_chrono_year);
        return LvalueRef::bind({
            temporary!(__tmp_113: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_112: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_112,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_112,
                        LvalueRef::bind(temporary!(__tmp_113 = 1))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_112),
                )
            })
            .as_ptr() as *mut std_chrono_year))
        });
    }
    pub unsafe fn operator_post_inc_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = (this.as_ptr() as *mut std_chrono_year);
        let mut old: std_chrono_year = (*this);
        {
            temporary!(__tmp_115: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_114: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_114,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_114,
                        LvalueRef::bind(temporary!(__tmp_115 = 1))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_114),
                )
            })
        };
        return old;
    }
    pub unsafe fn operator_post_dec_13(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = (this.as_ptr() as *mut std_chrono_year);
        let mut old: std_chrono_year = (*this);
        {
            temporary!(__tmp_117: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_116: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_116,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_116,
                        LvalueRef::bind(temporary!(__tmp_117 = 1))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_116),
                )
            })
        };
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year> {
        let this = (this.as_ptr() as *mut std_chrono_year);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
        (*this).value_ = ((((*this).value_ as i64)
            + (std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                &raw const (*n),
            )))) as i16);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year> {
        let this = (this.as_ptr() as *mut std_chrono_year);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
        (*this).value_ = ((((*this).value_ as i64)
            - (std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                &raw const (*n),
            )))) as i16);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_chrono_year);
        let other = (other.as_ptr() as *const std_chrono_year);
        return (((*this).value_ as i32) == ((*other).value_ as i32));
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_chrono_year);
        let other = (other.as_ptr() as *const std_chrono_year);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).value_ as i32),
            &((*other).value_ as i32),
        ));
    }
}
pub unsafe fn operator_add_48(
    a: LvalueRef<Const<std_chrono_year>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year {
    let a = (a.as_ptr() as *const std_chrono_year);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
    return {
        let mut __v: std_chrono_year = ZeroInitialization::zero_init();
        std_chrono_year::constructor_2(
            &raw mut __v,
            (((std_chrono_year::to_i32(LvalueRef::bind(&raw const (*a))) as i64)
                + (std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                    &raw const (*n),
                )))) as i32),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_weekday {
    value_: u8,
}
impl std_chrono_weekday {
    pub unsafe fn constructor_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).value_).write((if ((value) == (7_u32)) { 0_u32 } else { value } as u8));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = (date.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ );
        (&raw mut (*this).value_).write({ temporary!(__tmp_118: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());std_chrono_weekday::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_118 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) } );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = (date.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ );
        (&raw mut (*this).value_).write({ temporary!(__tmp_119: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());std_chrono_weekday::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_119 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) } );
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_chrono_weekday);
        return (((*this).value_ as i32) <= (6));
    }
    pub unsafe fn c_encoding(this: LvalueRef<Const<Self>>) -> u32 {
        let this = (this.as_ptr() as *const std_chrono_weekday);
        return ((*this).value_ as u32);
    }
    pub unsafe fn iso_encoding(this: LvalueRef<Const<Self>>) -> u32 {
        let this = (this.as_ptr() as *const std_chrono_weekday);
        return (if (((*this).value_ as i32) == (0)) {
            7
        } else {
            ((*this).value_ as i32)
        } as u32);
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_weekday>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_chrono_weekday);
        let other = (other.as_ptr() as *const std_chrono_weekday);
        return (((*this).value_ as i32) == ((*other).value_ as i32));
    }
    pub unsafe fn operator_inc_9(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = (this.as_ptr() as *mut std_chrono_weekday);
        return LvalueRef::bind({
            temporary!(__tmp_121: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_120: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_120,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_120,
                        LvalueRef::bind(temporary!(__tmp_121 = 1))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_120),
                )
            })
            .as_ptr() as *mut std_chrono_weekday))
        });
    }
    pub unsafe fn operator_dec_10(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = (this.as_ptr() as *mut std_chrono_weekday);
        return LvalueRef::bind({
            temporary!(__tmp_123: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_122: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_122,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_122,
                        LvalueRef::bind(temporary!(__tmp_123 = 1))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_122),
                )
            })
            .as_ptr() as *mut std_chrono_weekday))
        });
    }
    pub unsafe fn operator_post_inc_11(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = (this.as_ptr() as *mut std_chrono_weekday);
        let mut old: std_chrono_weekday = (*this);
        {
            temporary!(__tmp_125: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_124: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_124,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_124,
                        LvalueRef::bind(temporary!(__tmp_125 = 1))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_124),
                )
            })
        };
        return old;
    }
    pub unsafe fn operator_post_dec_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = (this.as_ptr() as *mut std_chrono_weekday);
        let mut old: std_chrono_weekday = (*this);
        {
            temporary!(__tmp_127: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_126: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_126,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_126,
                        LvalueRef::bind(temporary!(__tmp_127 = 1))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_126),
                )
            })
        };
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_weekday> {
        let this = (this.as_ptr() as *mut std_chrono_weekday);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        (*this).value_ = std_chrono_weekday::__of(
            ((((*this).value_ as i64) - (4_i64))
                + (std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                    &raw const (*n),
                )))),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_weekday> {
        let this = (this.as_ptr() as *mut std_chrono_weekday);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        return LvalueRef::bind({
            temporary!(__tmp_129: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_128: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_128,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                        &raw mut __tmp_128,
                        LvalueRef::bind(temporary!(
                            __tmp_129 = -std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*n)),
                            )
                        ))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_128),
                )
            })
            .as_ptr() as *mut std_chrono_weekday))
        });
    }
    unsafe fn __of(mut n: i64) -> u8 {
        let day: i64 = (((n) + (4_i64)) % (7_i64));
        return (if ((day) < (0_i64)) {
            ((day) + (7_i64))
        } else {
            day
        } as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_weekday_indexed {
    weekday_: std_chrono_weekday,
    index_: u8,
}
impl std_chrono_weekday_indexed {
    pub unsafe fn constructor_2(
        this: *mut Self,
        day: LvalueRef<Const<std_chrono_weekday>>,
        mut index: u32,
    ) {
        let day = (day.as_ptr() as *const std_chrono_weekday);
        (&raw mut (*this).weekday_).write((*day));
        (&raw mut (*this).index_).write((index as u8));
    }
    pub unsafe fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = (this.as_ptr() as *const std_chrono_weekday_indexed);
        return (*this).weekday_;
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> u32 {
        let this = (this.as_ptr() as *const std_chrono_weekday_indexed);
        return ((*this).index_ as u32);
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_chrono_weekday_indexed);
        return (std_chrono_weekday::ok(LvalueRef::bind(&raw const (*this).weekday_)))
            && (((*this).index_ as i32) >= (1))
            && (((*this).index_ as i32) <= (5));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_weekday_indexed>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_chrono_weekday_indexed);
        let _a0 = (_a0.as_ptr() as *const std_chrono_weekday_indexed);
        return ({
            let _other: *const std_chrono_weekday = &(*_a0).weekday_;
            std_chrono_weekday::operator_eq(
                LvalueRef::bind(&raw const (*this).weekday_),
                LvalueRef::bind(_other),
            )
        }) && (((*this).index_ as i32) == ((*_a0).index_ as i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_weekday_last {
    weekday_: std_chrono_weekday,
}
impl std_chrono_weekday_last {
    pub unsafe fn constructor_1(this: *mut Self, day: LvalueRef<Const<std_chrono_weekday>>) {
        let day = (day.as_ptr() as *const std_chrono_weekday);
        (&raw mut (*this).weekday_).write((*day));
    }
    pub unsafe fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = (this.as_ptr() as *const std_chrono_weekday_last);
        return (*this).weekday_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_chrono_weekday_last);
        return std_chrono_weekday::ok(LvalueRef::bind(&raw const (*this).weekday_));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_weekday_last>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_chrono_weekday_last);
        let _a0 = (_a0.as_ptr() as *const std_chrono_weekday_last);
        return ({
            let _other: *const std_chrono_weekday = &(*_a0).weekday_;
            std_chrono_weekday::operator_eq(
                LvalueRef::bind(&raw const (*this).weekday_),
                LvalueRef::bind(_other),
            )
        });
    }
}
impl std_chrono_weekday {
    pub unsafe fn operator_index_15(
        this: LvalueRef<Const<Self>>,
        mut index: u32,
    ) -> std_chrono_weekday_indexed {
        let this = (this.as_ptr() as *const std_chrono_weekday);
        return {
            let mut __v: std_chrono_weekday_indexed = ZeroInitialization::zero_init();
            std_chrono_weekday_indexed::constructor_2(
                &raw mut __v,
                LvalueRef::bind(&(*this)),
                index,
            );
            __v
        };
    }
}
impl std_chrono_weekday {
    pub unsafe fn operator_index_16(
        this: LvalueRef<Const<Self>>,
        mut _a0: std_chrono_last_spec,
    ) -> std_chrono_weekday_last {
        let this = (this.as_ptr() as *const std_chrono_weekday);
        return {
            let mut __v: std_chrono_weekday_last = ZeroInitialization::zero_init();
            std_chrono_weekday_last::constructor_1(&raw mut __v, LvalueRef::bind(&(*this)));
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_month_day_last {
    month_: std_chrono_month,
}
impl std_chrono_month_day_last {
    pub unsafe fn constructor_1(this: *mut Self, m: LvalueRef<Const<std_chrono_month>>) {
        let m = (m.as_ptr() as *const std_chrono_month);
        (&raw mut (*this).month_).write((*m));
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = (this.as_ptr() as *const std_chrono_month_day_last);
        return (*this).month_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_chrono_month_day_last);
        return std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_month_day_last>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_chrono_month_day_last);
        let _a0 = (_a0.as_ptr() as *const std_chrono_month_day_last);
        return ({
            let _other: *const std_chrono_month = &(*_a0).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        });
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month_day_last>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_chrono_month_day_last);
        let other = (other.as_ptr() as *const std_chrono_month_day_last);
        return ({
            let _other: *const std_chrono_month = &(*other).month_;
            std_chrono_month::operator_cmp(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_year_month {
    year_: std_chrono_year,
    month_: std_chrono_month,
}
impl std_chrono_year_month {
    pub unsafe fn constructor_2(
        this: *mut Self,
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
    ) {
        let y = (y.as_ptr() as *const std_chrono_year);
        let m = (m.as_ptr() as *const std_chrono_month);
        (&raw mut (*this).year_).write((*y));
        (&raw mut (*this).month_).write((*m));
    }
    pub unsafe fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = (this.as_ptr() as *const std_chrono_year_month);
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = (this.as_ptr() as *const std_chrono_year_month);
        return (*this).month_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_chrono_year_month);
        return (std_chrono_year::ok(LvalueRef::bind(&raw const (*this).year_)))
            && (std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_chrono_year_month);
        let _a0 = (_a0.as_ptr() as *const std_chrono_year_month);
        return ({
            let _other: *const std_chrono_year = &(*_a0).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) && ({
            let _other: *const std_chrono_month = &(*_a0).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        });
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year_month>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_chrono_year_month);
        let other = (other.as_ptr() as *const std_chrono_year_month);
        return if !({
            let _other: *const std_chrono_year = &(*other).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) {
            ({
                let _other: *const std_chrono_year = &(*other).year_;
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(&raw const (*this).year_),
                    LvalueRef::bind(_other),
                )
            })
        } else {
            ({
                let _other: *const std_chrono_month = &(*other).month_;
                std_chrono_month::operator_cmp(
                    LvalueRef::bind(&raw const (*this).month_),
                    LvalueRef::bind(_other),
                )
            })
        };
    }
}
pub unsafe fn operator_add_49(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = (a.as_ptr() as *const std_chrono_year_month);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
    let m: i64 = {
        temporary!(__tmp_130: std_chrono_month = ZeroInitialization::zero_init());
        (((std_chrono_month::to_u32(LvalueRef::bind(
            &(*(temporary!(
                __tmp_130 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
            ))),
        )) as i64)
            - (1_i64))
            + (std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                &raw const (*n),
            ))))
    };
    let y: i64 = if ((m) >= (0_i64)) {
        ((m) / (12_i64))
    } else {
        -(((11_i64) - (m)) / (12_i64))
    };
    return {
        temporary!(__tmp_132: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_131: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_133: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month = ZeroInitialization::zero_init();
            std_chrono_year_month::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_131,
                    std_chrono_year::constructor_2(
                        &raw mut __tmp_131,
                        (((std_chrono_year::to_i32(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_132 =
                                    std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                            )))
                        ),) as i64)
                            + (y)) as i32)
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_133,
                    std_chrono_month::constructor_2(
                        &raw mut __tmp_133,
                        ((((m) - ((y) * (12_i64))) + (1_i64)) as u32)
                    )
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_50(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = (a.as_ptr() as *const std_chrono_year_month);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
    return {
        temporary!(__tmp_135: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_134: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_136: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month = ZeroInitialization::zero_init();
            std_chrono_year_month::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_134 = ({
                        temporary!(
                            __tmp_135 =
                                std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                        );
                        operator_add_48(LvalueRef::bind(&mut __tmp_135), LvalueRef::bind(n))
                    })
                )),
                LvalueRef::bind(temporary!(
                    __tmp_136 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_51(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = (a.as_ptr() as *const std_chrono_year_month);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
    return {
        temporary!(__tmp_138: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_137: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        ({
            let _a: *const std_chrono_year_month = a;
            temporary!(
                __tmp_137,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_137,
                    LvalueRef::bind(temporary!(
                        __tmp_138 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_49(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_137))
        })
    };
}
pub unsafe fn operator_sub_52(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = (a.as_ptr() as *const std_chrono_year_month);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
    return {
        temporary!(__tmp_140: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_139: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        ({
            let _a: *const std_chrono_year_month = a;
            temporary!(
                __tmp_139,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_139,
                    LvalueRef::bind(temporary!(
                        __tmp_140 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_50(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_139))
        })
    };
}
impl std_chrono_year_month {
    pub unsafe fn operator_add_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = (this.as_ptr() as *mut std_chrono_year_month);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
        (*this) = ({
            let _a: *const std_chrono_year_month = &(*this);
            operator_add_49(LvalueRef::bind(_a), LvalueRef::bind(n))
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month {
    pub unsafe fn operator_sub_assign_7(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = (this.as_ptr() as *mut std_chrono_year_month);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
        (*this) = ({
            let _a: *const std_chrono_year_month = &(*this);
            operator_sub_51(LvalueRef::bind(_a), LvalueRef::bind(n))
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month {
    pub unsafe fn operator_add_assign_8(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = (this.as_ptr() as *mut std_chrono_year_month);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
        (*this) = ({
            let _a: *const std_chrono_year_month = &(*this);
            operator_add_50(LvalueRef::bind(_a), LvalueRef::bind(n))
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month {
    pub unsafe fn operator_sub_assign_9(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = (this.as_ptr() as *mut std_chrono_year_month);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
        (*this) = ({
            let _a: *const std_chrono_year_month = &(*this);
            operator_sub_52(LvalueRef::bind(_a), LvalueRef::bind(n))
        });
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_year_month_day {
    year_: std_chrono_year,
    month_: std_chrono_month,
    day_: std_chrono_day,
}
impl std_chrono_year_month_day {
    pub unsafe fn constructor_2(
        this: *mut Self,
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
        d: LvalueRef<Const<std_chrono_day>>,
    ) {
        let y = (y.as_ptr() as *const std_chrono_year);
        let m = (m.as_ptr() as *const std_chrono_month);
        let d = (d.as_ptr() as *const std_chrono_day);
        (&raw mut (*this).year_).write((*y));
        (&raw mut (*this).month_).write((*m));
        (&raw mut (*this).day_).write((*d));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = (date.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ );
        this.write ( { temporary!(__tmp_142: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());temporary!(__tmp_141: std_chrono_year_month_day = ZeroInitialization::zero_init());( * (temporary!(__tmp_141 = std_chrono_year_month_day::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_142 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) ) ) ) } ) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = (date.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ );
        this.write ( { temporary!(__tmp_144: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());temporary!(__tmp_143: std_chrono_year_month_day = ZeroInitialization::zero_init());( * (temporary!(__tmp_143 = std_chrono_year_month_day::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_144 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) ) ) ) } ) ;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_year_month_day_last>>,
    ) {
        let date = (date.as_ptr() as *const std_chrono_year_month_day_last);
        (&raw mut (*this).year_).write(std_chrono_year_month_day_last::year(LvalueRef::bind(
            &raw const (*date),
        )));
        (&raw mut (*this).month_).write(std_chrono_year_month_day_last::month(LvalueRef::bind(
            &raw const (*date),
        )));
        (&raw mut (*this).day_).write(std_chrono_year_month_day_last::day(LvalueRef::bind(
            &raw const (*date),
        )));
    }
    pub unsafe fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = (this.as_ptr() as *const std_chrono_year_month_day);
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = (this.as_ptr() as *const std_chrono_year_month_day);
        return (*this).month_;
    }
    pub unsafe fn day(this: LvalueRef<Const<Self>>) -> std_chrono_day {
        let this = (this.as_ptr() as *const std_chrono_year_month_day);
        return (*this).day_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_chrono_year_month_day);
        return (std_chrono_year::ok(LvalueRef::bind(&raw const (*this).year_)))
            && (std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_)))
            && (std_chrono_day::ok(LvalueRef::bind(&raw const (*this).day_)))
            && ((std_chrono_day::to_u32(LvalueRef::bind(&raw const (*this).day_)))
                <= ({
                    let _y: *const std_chrono_year = &(*this).year_;
                    let _m: *const std_chrono_month = &(*this).month_;
                    std_chrono_year_month_day::__last(LvalueRef::bind(_y), LvalueRef::bind(_m))
                }));
    }    pub unsafe fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = (this.as_ptr() as *const std_chrono_year_month_day);
        let m: i64 = (std_chrono_month::to_u32(LvalueRef::bind(&raw const (*this).month_)) as i64);
        let y: i64 = ((std_chrono_year::to_i32(LvalueRef::bind(&raw const (*this).year_)) as i64)
            - ((if ((m) <= (2_i64)) { 1 } else { 0 }) as i64));
        let era: i64 = ((if ((y) >= (0_i64)) {
            y
        } else {
            ((y) - (399_i64))
        }) / (400_i64));
        let of_era: i64 = ((y) - ((era) * (400_i64)));
        let of_year: i64 = ((((((153_i64)
            * (if ((m) > (2_i64)) {
                ((m) - (3_i64))
            } else {
                ((m) + (9_i64))
            }))
            + (2_i64))
            / (5_i64))
            + (std_chrono_day::to_u32(LvalueRef::bind(&raw const (*this).day_)) as i64))
            - (1_i64));
        let n: i64 = (((((of_era) * (365_i64)) + ((of_era) / (4_i64))) - ((of_era) / (100_i64)))
            + (of_year));
        return {
            temporary!(__tmp_146: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_145: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_145, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(&raw mut __tmp_145, LvalueRef::bind(temporary!(__tmp_146 = ( ( ( ( ( ( era ) * ( 146097_i64 ) ) ) + ( n ) ) ) - ( 719468_i64 ) ) ) )) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____15(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = (this.as_ptr() as *const std_chrono_year_month_day);
        return {
            temporary!(__tmp_148: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_147: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_147 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_148 = std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_day>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_chrono_year_month_day);
        let _a0 = (_a0.as_ptr() as *const std_chrono_year_month_day);
        return ({
            let _other: *const std_chrono_year = &(*_a0).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) && (({
            let _other: *const std_chrono_month = &(*_a0).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        }) && ({
            let _other: *const std_chrono_day = &(*_a0).day_;
            std_chrono_day::operator_eq(
                LvalueRef::bind(&raw const (*this).day_),
                LvalueRef::bind(_other),
            )
        }));
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year_month_day>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_chrono_year_month_day);
        let other = (other.as_ptr() as *const std_chrono_year_month_day);
        if !({
            let _other: *const std_chrono_year = &(*other).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) {
            return ({
                let _other: *const std_chrono_year = &(*other).year_;
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(&raw const (*this).year_),
                    LvalueRef::bind(_other),
                )
            });
        }
        if !({
            let _other: *const std_chrono_month = &(*other).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        }) {
            return ({
                let _other: *const std_chrono_month = &(*other).month_;
                std_chrono_month::operator_cmp(
                    LvalueRef::bind(&raw const (*this).month_),
                    LvalueRef::bind(_other),
                )
            });
        }
        return ({
            let _other: *const std_chrono_day = &(*other).day_;
            std_chrono_day::operator_cmp(
                LvalueRef::bind(&raw const (*this).day_),
                LvalueRef::bind(_other),
            )
        });
    }
    pub unsafe fn __last(
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
    ) -> u32 {
        let y = (y.as_ptr() as *const std_chrono_year);
        let m = (m.as_ptr() as *const std_chrono_month);
        let n: u32 = std_chrono_month::to_u32(LvalueRef::bind(&raw const (*m)));
        if ((n) == (2_u32)) {
            return (if std_chrono_year::is_leap(LvalueRef::bind(&raw const (*y))) {
                29
            } else {
                28
            } as u32);
        }
        return (if ((n) == (4_u32)) || ((n) == (6_u32)) || ((n) == (9_u32)) || ((n) == (11_u32)) {
            30
        } else {
            31
        } as u32);
    }
    unsafe fn __of(mut n: i64) -> std_chrono_year_month_day {
        n += 719468_i64;
        let era: i64 = ((if ((n) >= (0_i64)) {
            n
        } else {
            ((n) - (146096_i64))
        }) / (146097_i64));
        let of_era: i64 = ((n) - ((era) * (146097_i64)));
        let y: i64 = (((((of_era) - ((of_era) / (1460_i64))) + ((of_era) / (36524_i64)))
            - ((of_era) / (146096_i64)))
            / (365_i64));
        let of_year: i64 = ((of_era) - ((((365_i64) * (y)) + ((y) / (4_i64))) - ((y) / (100_i64))));
        let m: i64 = ((((5_i64) * (of_year)) + (2_i64)) / (153_i64));
        let d: i64 = (((of_year) - ((((153_i64) * (m)) + (2_i64)) / (5_i64))) + (1_i64));
        return {
            temporary!(__tmp_149: std_chrono_year = ZeroInitialization::zero_init());
            temporary!(__tmp_150: std_chrono_month = ZeroInitialization::zero_init());
            temporary!(__tmp_151: std_chrono_day = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
                std_chrono_year_month_day::constructor_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_149,
                        std_chrono_year::constructor_2(
                            &raw mut __tmp_149,
                            ((((y) + ((era) * (400_i64)))
                                + ((if ((m) >= (10_i64)) { 1 } else { 0 }) as i64))
                                as i32)
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_150,
                        std_chrono_month::constructor_2(
                            &raw mut __tmp_150,
                            (if ((m) < (10_i64)) {
                                ((m) + (3_i64))
                            } else {
                                ((m) - (9_i64))
                            } as u32)
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_151,
                        std_chrono_day::constructor_2(&raw mut __tmp_151, (d as u32))
                    )),
                );
                __v
            }
        };
    }
}
pub unsafe fn operator_add_53(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = (a.as_ptr() as *const std_chrono_year_month_day);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
    let m: std_chrono_year_month = {
        temporary!(__tmp_153: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_154: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_152: std_chrono_year_month = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_152,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_152,
                    LvalueRef::bind(temporary!(
                        __tmp_153 =
                            std_chrono_year_month_day::year(LvalueRef::bind(&raw const (*a)),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_154 =
                            std_chrono_year_month_day::month(LvalueRef::bind(&raw const (*a)),)
                    ))
                )
            );
            operator_add_49(LvalueRef::bind(&mut __tmp_152), LvalueRef::bind(n))
        })
    };
    return {
        temporary!(__tmp_155: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_156: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_157: std_chrono_day = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_155 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_156 = std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_157 = std_chrono_year_month_day::day(LvalueRef::bind(&raw const (*a)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_54(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = (a.as_ptr() as *const std_chrono_year_month_day);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
    return {
        temporary!(__tmp_159: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_158: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_160: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_161: std_chrono_day = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_158 = ({
                        temporary!(
                            __tmp_159 =
                                std_chrono_year_month_day::year(LvalueRef::bind(&raw const (*a)),)
                        );
                        operator_add_48(LvalueRef::bind(&mut __tmp_159), LvalueRef::bind(n))
                    })
                )),
                LvalueRef::bind(temporary!(
                    __tmp_160 = std_chrono_year_month_day::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_161 = std_chrono_year_month_day::day(LvalueRef::bind(&raw const (*a)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_55(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = (a.as_ptr() as *const std_chrono_year_month_day);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
    return {
        temporary!(__tmp_163: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_162: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        ({
            let _a: *const std_chrono_year_month_day = a;
            temporary!(
                __tmp_162,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_162,
                    LvalueRef::bind(temporary!(
                        __tmp_163 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_53(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_162))
        })
    };
}
pub unsafe fn operator_sub_56(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = (a.as_ptr() as *const std_chrono_year_month_day);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
    return {
        temporary!(__tmp_165: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_164: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        ({
            let _a: *const std_chrono_year_month_day = a;
            temporary!(
                __tmp_164,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_164,
                    LvalueRef::bind(temporary!(
                        __tmp_165 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_54(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_164))
        })
    };
}
impl std_chrono_year_month_day {
    pub unsafe fn operator_add_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = (this.as_ptr() as *mut std_chrono_year_month_day);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
        (*this) = ({
            let _a: *const std_chrono_year_month_day = &(*this);
            operator_add_53(LvalueRef::bind(_a), LvalueRef::bind(n))
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day {
    pub unsafe fn operator_sub_assign_7(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = (this.as_ptr() as *mut std_chrono_year_month_day);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
        (*this) = ({
            let _a: *const std_chrono_year_month_day = &(*this);
            operator_sub_55(LvalueRef::bind(_a), LvalueRef::bind(n))
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day {
    pub unsafe fn operator_add_assign_8(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = (this.as_ptr() as *mut std_chrono_year_month_day);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
        (*this) = ({
            let _a: *const std_chrono_year_month_day = &(*this);
            operator_add_54(LvalueRef::bind(_a), LvalueRef::bind(n))
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day {
    pub unsafe fn operator_sub_assign_9(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = (this.as_ptr() as *mut std_chrono_year_month_day);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
        (*this) = ({
            let _a: *const std_chrono_year_month_day = &(*this);
            operator_sub_56(LvalueRef::bind(_a), LvalueRef::bind(n))
        });
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_year_month_day_last {
    year_: std_chrono_year,
    last_: std_chrono_month_day_last,
}
impl std_chrono_year_month_day_last {
    pub unsafe fn constructor_1(
        this: *mut Self,
        y: LvalueRef<Const<std_chrono_year>>,
        last: LvalueRef<Const<std_chrono_month_day_last>>,
    ) {
        let y = (y.as_ptr() as *const std_chrono_year);
        let last = (last.as_ptr() as *const std_chrono_month_day_last);
        (&raw mut (*this).year_).write((*y));
        (&raw mut (*this).last_).write((*last));
    }
    pub unsafe fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = (this.as_ptr() as *const std_chrono_year_month_day_last);
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = (this.as_ptr() as *const std_chrono_year_month_day_last);
        return std_chrono_month_day_last::month(LvalueRef::bind(&raw const (*this).last_));
    }
    pub unsafe fn month_day_last(this: LvalueRef<Const<Self>>) -> std_chrono_month_day_last {
        let this = (this.as_ptr() as *const std_chrono_year_month_day_last);
        return (*this).last_;
    }
    pub unsafe fn day(this: LvalueRef<Const<Self>>) -> std_chrono_day {
        let this = (this.as_ptr() as *const std_chrono_year_month_day_last);
        return {
            temporary!(__tmp_166: std_chrono_month = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_day = ZeroInitialization::zero_init();
                std_chrono_day::constructor_2(
                    &raw mut __v,
                    ({
                        let _y: *const std_chrono_year = &(*this).year_;
                        temporary!(
                            __tmp_166 = std_chrono_month_day_last::month(LvalueRef::bind(
                                &raw const (*this).last_
                            ),)
                        );
                        std_chrono_year_month_day::__last(
                            LvalueRef::bind(_y),
                            LvalueRef::bind(&mut __tmp_166),
                        )
                    }),
                );
                __v
            }
        };
    }    pub unsafe fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = (this.as_ptr() as *const std_chrono_year_month_day_last);
        return {
            temporary!(__tmp_168: std_chrono_month = ZeroInitialization::zero_init());
            temporary!(__tmp_169: std_chrono_day = ZeroInitialization::zero_init());
            temporary!(__tmp_167: std_chrono_year_month_day = ZeroInitialization::zero_init());
            std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_167, std_chrono_year_month_day::constructor_2(&raw mut __tmp_167, LvalueRef::bind(& ( * this ) . year_ ), LvalueRef::bind(temporary!(__tmp_168 = std_chrono_month_day_last::month ( LvalueRef::bind(&raw const ( * this ) . last_ ) , ) ) ), LvalueRef::bind(temporary!(__tmp_169 = std_chrono_year_month_day_last::day ( LvalueRef::bind(this ) , ) ) )) ) ) ) ) , )
        };
    }
    pub unsafe fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____11(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = (this.as_ptr() as *const std_chrono_year_month_day_last);
        return {
            temporary!(__tmp_171: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_170: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_170 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_171 = std_chrono_year_month_day_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_chrono_year_month_day_last);
        return (std_chrono_year::ok(LvalueRef::bind(&raw const (*this).year_)))
            && (std_chrono_month_day_last::ok(LvalueRef::bind(&raw const (*this).last_)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_day_last>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_chrono_year_month_day_last);
        let _a0 = (_a0.as_ptr() as *const std_chrono_year_month_day_last);
        return ({
            let _other: *const std_chrono_year = &(*_a0).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) && ({
            let _arg0: *const std_chrono_month_day_last = &(*_a0).last_;
            std_chrono_month_day_last::operator_eq(
                LvalueRef::bind(&raw const (*this).last_),
                LvalueRef::bind(_arg0),
            )
        });
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year_month_day_last>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_chrono_year_month_day_last);
        let other = (other.as_ptr() as *const std_chrono_year_month_day_last);
        return if !({
            let _other: *const std_chrono_year = &(*other).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) {
            ({
                let _other: *const std_chrono_year = &(*other).year_;
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(&raw const (*this).year_),
                    LvalueRef::bind(_other),
                )
            })
        } else {
            ({
                let _other: *const std_chrono_month_day_last = &(*other).last_;
                std_chrono_month_day_last::operator_cmp(
                    LvalueRef::bind(&raw const (*this).last_),
                    LvalueRef::bind(_other),
                )
            })
        };
    }
}
impl std_chrono_year_month_day {}
pub unsafe fn operator_add_57(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = (a.as_ptr() as *const std_chrono_year_month_day_last);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
    let m: std_chrono_year_month = {
        temporary!(__tmp_173: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_174: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_172: std_chrono_year_month = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_172,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_172,
                    LvalueRef::bind(temporary!(
                        __tmp_173 =
                            std_chrono_year_month_day_last::year(LvalueRef::bind(&raw const (*a)),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_174 = std_chrono_year_month_day_last::month(LvalueRef::bind(
                            &raw const (*a)
                        ),)
                    ))
                )
            );
            operator_add_49(LvalueRef::bind(&mut __tmp_172), LvalueRef::bind(n))
        })
    };
    return {
        temporary!(__tmp_175: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_177: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_176: std_chrono_month_day_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day_last = ZeroInitialization::zero_init();
            std_chrono_year_month_day_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_175 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_176,
                    std_chrono_month_day_last::constructor_1(
                        &raw mut __tmp_176,
                        LvalueRef::bind(temporary!(
                            __tmp_177 =
                                std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                        ))
                    )
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_58(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = (a.as_ptr() as *const std_chrono_year_month_day_last);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
    return {
        temporary!(__tmp_179: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_178: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_181: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_180: std_chrono_month_day_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day_last = ZeroInitialization::zero_init();
            std_chrono_year_month_day_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_178 = ({
                        temporary!(
                            __tmp_179 = std_chrono_year_month_day_last::year(LvalueRef::bind(
                                &raw const (*a)
                            ),)
                        );
                        operator_add_48(LvalueRef::bind(&mut __tmp_179), LvalueRef::bind(n))
                    })
                )),
                LvalueRef::bind(temporary!(
                    __tmp_180,
                    std_chrono_month_day_last::constructor_1(
                        &raw mut __tmp_180,
                        LvalueRef::bind(temporary!(
                            __tmp_181 = std_chrono_year_month_day_last::month(LvalueRef::bind(
                                &raw const (*a)
                            ),)
                        ))
                    )
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_59(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = (a.as_ptr() as *const std_chrono_year_month_day_last);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
    return {
        temporary!(__tmp_183: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_182: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        ({
            let _a: *const std_chrono_year_month_day_last = a;
            temporary!(
                __tmp_182,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_182,
                    LvalueRef::bind(temporary!(
                        __tmp_183 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_57(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_182))
        })
    };
}
pub unsafe fn operator_sub_60(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = (a.as_ptr() as *const std_chrono_year_month_day_last);
    let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
    return {
        temporary!(__tmp_185: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_184: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        ({
            let _a: *const std_chrono_year_month_day_last = a;
            temporary!(
                __tmp_184,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_184,
                    LvalueRef::bind(temporary!(
                        __tmp_185 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_58(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_184))
        })
    };
}
impl std_chrono_year_month_day_last {
    pub unsafe fn operator_add_assign_2(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = (this.as_ptr() as *mut std_chrono_year_month_day_last);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
        (*this) = ({
            let _a: *const std_chrono_year_month_day_last = &(*this);
            operator_add_57(LvalueRef::bind(_a), LvalueRef::bind(n))
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day_last {
    pub unsafe fn operator_sub_assign_3(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = (this.as_ptr() as *mut std_chrono_year_month_day_last);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__);
        (*this) = ({
            let _a: *const std_chrono_year_month_day_last = &(*this);
            operator_sub_59(LvalueRef::bind(_a), LvalueRef::bind(n))
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day_last {
    pub unsafe fn operator_add_assign_4(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = (this.as_ptr() as *mut std_chrono_year_month_day_last);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
        (*this) = ({
            let _a: *const std_chrono_year_month_day_last = &(*this);
            operator_add_58(LvalueRef::bind(_a), LvalueRef::bind(n))
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day_last {
    pub unsafe fn operator_sub_assign_5(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = (this.as_ptr() as *mut std_chrono_year_month_day_last);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__);
        (*this) = ({
            let _a: *const std_chrono_year_month_day_last = &(*this);
            operator_sub_60(LvalueRef::bind(_a), LvalueRef::bind(n))
        });
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_div_61(
    a: LvalueRef<Const<std_chrono_year>>,
    b: LvalueRef<Const<std_chrono_month>>,
) -> std_chrono_year_month {
    let a = (a.as_ptr() as *const std_chrono_year);
    let b = (b.as_ptr() as *const std_chrono_month);
    return {
        let mut __v: std_chrono_year_month = ZeroInitialization::zero_init();
        std_chrono_year_month::constructor_2(&raw mut __v, LvalueRef::bind(a), LvalueRef::bind(b));
        __v
    };
}
pub unsafe fn operator_div_62(
    a: LvalueRef<Const<std_chrono_year>>,
    mut b: i32,
) -> std_chrono_year_month {
    let a = (a.as_ptr() as *const std_chrono_year);
    return {
        temporary!(__tmp_186: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month = ZeroInitialization::zero_init();
            std_chrono_year_month::constructor_2(
                &raw mut __v,
                LvalueRef::bind(a),
                LvalueRef::bind(temporary!(
                    __tmp_186,
                    std_chrono_month::constructor_2(&raw mut __tmp_186, (b as u32))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_div_63(
    a: LvalueRef<Const<std_chrono_year_month>>,
    mut b: i32,
) -> std_chrono_year_month_day {
    let a = (a.as_ptr() as *const std_chrono_year_month);
    return {
        temporary!(__tmp_187: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_188: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_189: std_chrono_day = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_187 = std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_188 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_189,
                    std_chrono_day::constructor_2(&raw mut __tmp_189, (b as u32))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_div_64(
    a: LvalueRef<Const<std_chrono_year_month>>,
    mut _a1: std_chrono_last_spec,
) -> std_chrono_year_month_day_last {
    let a = (a.as_ptr() as *const std_chrono_year_month);
    return {
        temporary!(__tmp_190: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_192: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_191: std_chrono_month_day_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day_last = ZeroInitialization::zero_init();
            std_chrono_year_month_day_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_190 = std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_191,
                    std_chrono_month_day_last::constructor_1(
                        &raw mut __tmp_191,
                        LvalueRef::bind(temporary!(
                            __tmp_192 =
                                std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                        ))
                    )
                )),
            );
            __v
        }
    };
}
pub unsafe fn __fractional_width_65(mut den: i64) -> u32 {
    let mut twos: u32 = 0_u32;
    let mut fives: u32 = 0_u32;
    'loop_: while (((den) % (2_i64)) == (0_i64)) {
        'for_body: {
            twos.prefix_inc();
        }
        den /= 2_i64;
    }
    'loop_: while (((den) % (5_i64)) == (0_i64)) {
        'for_body: {
            fives.prefix_inc();
        }
        den /= 5_i64;
    }
    let width: u32 = if ((twos) > (fives)) { twos } else { fives };
    return if ((den) != (1_i64)) {
        6_u32
    } else {
        if ((width) > (18_u32)) { 18_u32 } else { width }
    };
}
pub unsafe fn __pow10_66(mut n: u32) -> i64 {
    let mut value: i64 = 1_i64;
    'loop_: while ((n) != (0_u32)) {
        'for_body: {
            value *= 10_i64;
        }
        n.prefix_dec();
    }
    return value;
}
pub static mut fractional_width_67: libcc2rs::LazyStatic<u32> =
    libcc2rs::LazyStatic::new(|| unsafe { __fractional_width_65((1000 as i64)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___ {
    negative_: bool,
    hours_: std_chrono_duration_long__std_ratio_3600__1__,
    minutes_: std_chrono_duration_long__std_ratio_60__1__,
    seconds_: std_chrono_duration_long__std_ratio_1__1__,
    subseconds_: std_chrono_duration_long__std_ratio_1__1000__,
}
impl std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut d: std_chrono_duration_long__std_ratio_1__1000__,
    ) {
        (&raw mut (*this).negative_).write({ temporary!(__tmp_193: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());libcc2rs::is_lt((( { let _a: *const std_chrono_duration_long__std_ratio_1__1000__  = & d ; temporary!(__tmp_193 = std_chrono_duration_long__std_ratio_1__1000__::zero ( ) ); operator_cmp_27 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_193 ) , ) } ) )) } );
        (&raw mut (*this).hours_).write({ temporary!(__tmp_194: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());( { temporary!(__tmp_194 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( d , ) ); duration_cast_12 ( LvalueRef ::bind ( & mut __tmp_194 ) , ) } ) } );
        (&raw mut (*this).minutes_).write({ temporary!(__tmp_196: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());temporary!(__tmp_195: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());( { temporary!(__tmp_195 = ( { temporary!(__tmp_196 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( d , ) ); operator_sub_20 ( LvalueRef ::bind ( & mut __tmp_196 ) , LvalueRef ::bind ( & ( * this ) . hours_ ) , ) } ) ); duration_cast_13 ( LvalueRef ::bind ( & mut __tmp_195 ) , ) } ) } );
        (&raw mut (*this).seconds_).write({ temporary!(__tmp_199: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());temporary!(__tmp_198: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());temporary!(__tmp_197: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());( { temporary!(__tmp_197 = ( { temporary!(__tmp_198 = ( { temporary!(__tmp_199 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( d , ) ); operator_sub_20 ( LvalueRef ::bind ( & mut __tmp_199 ) , LvalueRef ::bind ( & ( * this ) . hours_ ) , ) } ) ); let _b: *const std_chrono_duration_long__std_ratio_60__1__  = & ( * this ) . minutes_ ; operator_sub_21 ( LvalueRef ::bind ( & mut __tmp_198 ) , LvalueRef ::bind ( _b ) , ) } ) ); duration_cast_14 ( LvalueRef ::bind ( & mut __tmp_197 ) , ) } ) } );
        (&raw mut (*this).subseconds_).write({ temporary!(__tmp_203: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());temporary!(__tmp_202: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());temporary!(__tmp_201: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());temporary!(__tmp_200: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());( { temporary!(__tmp_200 = ( { temporary!(__tmp_201 = ( { temporary!(__tmp_202 = ( { temporary!(__tmp_203 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( d , ) ); operator_sub_20 ( LvalueRef ::bind ( & mut __tmp_203 ) , LvalueRef ::bind ( & ( * this ) . hours_ ) , ) } ) ); let _b: *const std_chrono_duration_long__std_ratio_60__1__  = & ( * this ) . minutes_ ; operator_sub_21 ( LvalueRef ::bind ( & mut __tmp_202 ) , LvalueRef ::bind ( _b ) , ) } ) ); let _b: *const std_chrono_duration_long__std_ratio_1__1__  = & ( * this ) . seconds_ ; operator_sub_22 ( LvalueRef ::bind ( & mut __tmp_201 ) , LvalueRef ::bind ( _b ) , ) } ) ); duration_cast_15 ( LvalueRef ::bind ( & mut __tmp_200 ) , ) } ) } );
    }
    pub unsafe fn hours(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_3600__1__ {
        let this = (this.as_ptr()
            as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___);
        return (*this).hours_;
    }
    pub unsafe fn minutes(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_60__1__ {
        let this = (this.as_ptr()
            as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___);
        return (*this).minutes_;
    }
    pub unsafe fn seconds(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1__ {
        let this = (this.as_ptr()
            as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___);
        return (*this).seconds_;
    }
    pub unsafe fn subseconds(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1000__ {
        let this = (this.as_ptr()
            as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___);
        return (*this).subseconds_;
    }
    unsafe fn __abs(
        mut d: std_chrono_duration_long__std_ratio_1__1000__,
    ) -> std_chrono_duration_long__std_ratio_1__1000__ {
        {
            return abs_32(d);
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut February_69: libcc2rs::LazyStatic<std_chrono_month> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let mut __v: std_chrono_month = ZeroInitialization::zero_init();
            std_chrono_month::constructor_2(&raw mut __v, 2_u32);
            __v
        }
    });
pub static mut Thursday_70: libcc2rs::LazyStatic<std_chrono_weekday> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let mut __v: std_chrono_weekday = ZeroInitialization::zero_init();
            std_chrono_weekday::constructor_2(&raw mut __v, 4_u32);
            __v
        }
    });
pub unsafe fn operator_literal_y_71(mut n: u64) -> std_chrono_year {
    return {
        let mut __v: std_chrono_year = ZeroInitialization::zero_init();
        std_chrono_year::constructor_2(&raw mut __v, (n as i32));
        __v
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut d: std_chrono_year_month_day = {
        temporary!(__tmp_205: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_204: std_chrono_year_month = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_204 = ({
                    temporary!(__tmp_205 = operator_literal_y_71(2024_u64,));
                    operator_div_62(LvalueRef::bind(&mut __tmp_205), 2)
                })
            );
            operator_div_63(LvalueRef::bind(&mut __tmp_204), 29)
        })
    };
    let mut s : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const d ) , ) ;
    {
        temporary!(__tmp_206: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        libc:: printf ( c"%ld %d\n" .as_ptr() as *const libc::c_char , ( ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_206 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const s ) , ) ) ) ) ) , ) as i64 ) ) , ( ( std_chrono_year_month_day::ok ( LvalueRef::bind(&raw const d ) , ) as i32 ) ) , )
    };
    object!(e, (std_chrono_year_month_day), |e| {
        temporary!(__tmp_209: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_208: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_207: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
        std_chrono_year_month_day::constructor_3(
            e,
            LvalueRef::bind(temporary!(
                __tmp_207 = ({
                    let _t: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & s ;
                    temporary!(
                        __tmp_208,
                        std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                            &raw mut __tmp_208,
                            LvalueRef::bind(temporary!(__tmp_209 = 366))
                        )
                    );
                    operator_add_34(LvalueRef::bind(_t), LvalueRef::bind(&mut __tmp_208))
                })
            )),
        )
    });
    {
        temporary!(__tmp_210: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_211: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_212: std_chrono_day = ZeroInitialization::zero_init());
        temporary!(__tmp_213: std_chrono_weekday = ZeroInitialization::zero_init());
        libc::printf(
            c"%d-%u-%u %u\n".as_ptr() as *const libc::c_char,
            (std_chrono_year::to_i32(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_210 = std_chrono_year_month_day::year(LvalueRef::bind(&raw const e),)
                ))),
            ))),
            (std_chrono_month::to_u32(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_211 = std_chrono_year_month_day::month(LvalueRef::bind(&raw const e),)
                ))),
            ))),
            (std_chrono_day::to_u32(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_212 = std_chrono_year_month_day::day(LvalueRef::bind(&raw const e),)
                ))),
            ))),
            (std_chrono_weekday::c_encoding(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_213,
                    std_chrono_weekday::constructor_3(&raw mut __tmp_213, LvalueRef::bind(&s))
                ))),
            ))),
        )
    };
    let mut l: std_chrono_year_month_day_last = {
        temporary!(__tmp_215: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_214: std_chrono_year_month = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_214 = ({
                    temporary!(__tmp_215 = operator_literal_y_71(2023_u64,));
                    operator_div_61(
                        LvalueRef::bind(&mut __tmp_215),
                        LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut February_69))),
                    )
                })
            );
            operator_div_64(
                LvalueRef::bind(&mut __tmp_214),
                (*libcc2rs::LazyStatic::get(&raw mut last_47)),
            )
        })
    };
    {
        temporary!(__tmp_216: std_chrono_day = ZeroInitialization::zero_init());
        temporary!(__tmp_217: std_chrono_year_month_day = ZeroInitialization::zero_init());
        temporary!(__tmp_218: std_chrono_weekday = ZeroInitialization::zero_init());
        libc::printf(
            c"%u %d %d\n".as_ptr() as *const libc::c_char,
            (std_chrono_day::to_u32(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_216 = std_chrono_year_month_day_last::day(LvalueRef::bind(&raw const l),)
                ))),
            ))),
            (libcc2rs::is_gt(
                ({
                    temporary!(
                        __tmp_217,
                        std_chrono_year_month_day::constructor_5(
                            &raw mut __tmp_217,
                            LvalueRef::bind(&l)
                        )
                    );
                    std_chrono_year_month_day::operator_cmp(
                        LvalueRef::bind(&raw const d),
                        LvalueRef::bind(&mut __tmp_217),
                    )
                }),
            ) as i32),
            (std_chrono_weekday::operator_eq(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_218,
                        std_chrono_weekday::constructor_3(&raw mut __tmp_218, LvalueRef::bind(&s))
                    ))),
                ),
                LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut Thursday_70))),
            ) as i32),
        )
    };
    object!(
        h,
        (std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___),
        |h| {
            temporary!(__tmp_219: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_220: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
            std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::constructor_2(
                h,
                ({
                    temporary!(__tmp_219 = operator_literal_s_42(3723_u64,));
                    temporary!(__tmp_220 = operator_literal_ms_44(5_u64,));
                    operator_add_17(
                        LvalueRef::bind(&mut __tmp_219),
                        LvalueRef::bind(&mut __tmp_220),
                    )
                }),
            )
        }
    );
    {
        temporary!(__tmp_221: std_chrono_duration_long__std_ratio_3600__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_222: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_223: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_224: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        libc:: printf ( c"%ld %ld %ld %ld\n" .as_ptr() as *const libc::c_char , ( ( std_chrono_duration_long__std_ratio_3600__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_221 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::hours ( LvalueRef::bind(&raw const h ) , ) ) ) ) ) , ) as i64 ) ) , ( ( std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_222 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::minutes ( LvalueRef::bind(&raw const h ) , ) ) ) ) ) , ) as i64 ) ) , ( ( std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_223 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::seconds ( LvalueRef::bind(&raw const h ) , ) ) ) ) ) , ) as i64 ) ) , ( ( std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_224 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::subseconds ( LvalueRef::bind(&raw const h ) , ) ) ) ) ) , ) as i64 ) ) , )
    };
    let mut t : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_226: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());temporary!(__tmp_225: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ = ZeroInitialization::zero_init());( { temporary!(__tmp_225, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __tmp_225, LvalueRef::bind(temporary!(__tmp_226 = operator_literal_s_42 ( 100000_u64 , ) ) )) ); floor_33 ( LvalueRef ::bind ( & mut __tmp_225 ) , ) } ) } ;
    {
        temporary!(__tmp_227: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_229: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_228: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        libc:: printf ( c"%ld %ld\n" .as_ptr() as *const libc::c_char , ( ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_227 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const t ) , ) ) ) ) ) , ) as i64 ) ) , ( ( std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_228 = ( { temporary!(__tmp_229 = operator_literal_ms_44 ( 1500_u64 , ) ); round_31 ( LvalueRef ::bind ( & mut __tmp_229 ) , ) } ) ) ) ) ) , ) as i64 ) ) , )
    };
    let mut m: std_chrono_year_month_day = {
        temporary!(__tmp_231: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_230: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        ({
            let _a: *const std_chrono_year_month_day = &d;
            temporary!(
                __tmp_230,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                    &raw mut __tmp_230,
                    LvalueRef::bind(temporary!(__tmp_231 = 12))
                )
            );
            operator_add_53(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_230))
        })
    };
    {
        temporary!(__tmp_232: std_chrono_year = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (std_chrono_year::to_i32(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_232 = std_chrono_year_month_day::year(LvalueRef::bind(&raw const m),)
                ))),
            ))),
            (std_chrono_year_month_day::ok(LvalueRef::bind(&raw const m)) as i32),
        )
    };
    let mut p : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = std_chrono_system_clock::from_time_t ( (1000 as ::libc::time_t) , ) ;
    {
        temporary!(__tmp_234: std_chrono_duration_long__std_ratio_3600__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_233: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_236: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_235: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        libc::printf(
            c"%ld %d\n".as_ptr() as *const libc::c_char,
            (({
                temporary!(
                    __tmp_233 = ({
                        let _t: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = & p ;
                        temporary!(__tmp_234 = operator_literal_h_40(1_u64,));
                        operator_add_35(LvalueRef::bind(_t), LvalueRef::bind(&mut __tmp_234))
                    })
                );
                std_chrono_system_clock::to_time_t(LvalueRef::bind(&mut __tmp_233))
            }) as i64),
            (libcc2rs::is_lt(
                ({
                    let _a: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = & p ;
                    temporary!(
                        __tmp_235 = ({
                            let _t: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = & p ;
                            temporary!(__tmp_236 = operator_literal_ns_45(1_u64,));
                            operator_add_36(LvalueRef::bind(_t), LvalueRef::bind(&mut __tmp_236))
                        })
                    );
                    operator_cmp_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_235))
                }),
            ) as i32),
        )
    };
    let mut mi: std_chrono_duration_long__std_ratio_60__1__ = operator_literal_min_41(90_u64);
    {
        temporary!(__tmp_239: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_238: std_chrono_duration_long__std_ratio_3600__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_237: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_237,
                std_chrono_duration_long__std_ratio_60__1__::constructor_4_3(
                    &raw mut __tmp_237,
                    LvalueRef::bind(temporary!(
                        __tmp_238,
                        std_chrono_duration_long__std_ratio_3600__1__::constructor_3_2(
                            &raw mut __tmp_238,
                            LvalueRef::bind(temporary!(__tmp_239 = 1))
                        )
                    ))
                )
            );
            std_chrono_duration_long__std_ratio_60__1__::operator_rem_assign_18_long(
                LvalueRef::bind(&raw mut mi),
                LvalueRef::bind(&mut __tmp_237),
            )
        })
    };
    libc::printf(
        c"%ld\n".as_ptr() as *const libc::c_char,
        (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(&raw const mi)) as i64),
    );
    {
        temporary!(__tmp_241: std_chrono_duration_long_double__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_240: std_chrono_duration_double__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (((std_chrono_duration_double__std_ratio_1__1000__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_240,
                    std_chrono_duration_double__std_ratio_1__1000__::constructor_4_2(
                        &raw mut __tmp_240,
                        LvalueRef::bind(temporary!(__tmp_241 = operator_literal_s_43(1.5_f64,)))
                    )
                ))),
            ))) == (1500_f64)) as i32),
        )
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut is_steady_39);
    libcc2rs::LazyStatic::get(&raw mut last_47);
    libcc2rs::LazyStatic::get(&raw mut fractional_width_67);
    libcc2rs::LazyStatic::get(&raw mut February_69);
    libcc2rs::LazyStatic::get(&raw mut Thursday_70);
}
