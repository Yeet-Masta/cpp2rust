#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut num_0: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_2: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1000000000 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__1000000000_ {
    __empty: EmptyObject,
}
pub static mut num_4: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1000000000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_5: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1000000000__1_ {
    __empty: EmptyObject,
}
pub static mut num_6: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((60_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_7: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_60__1_ {
    __empty: EmptyObject,
}
pub static mut num_8: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((3600_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_9: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_3600__1_ {
    __empty: EmptyObject,
}
pub static mut num_10: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((86400_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_11: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_86400__1_ {
    __empty: EmptyObject,
}
pub static mut num_12: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_13: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (86400 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__86400_ {
    __empty: EmptyObject,
}
pub static mut num_15: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_16: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (60 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__60_ {
    __empty: EmptyObject,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_0: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = duration_cast_18 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
        return (*this).count_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000000000__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1000000000__;
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        return {
            temporary!(__tmp_1: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_1 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_2: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_2 = duration_cast_19 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_3: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_3 = duration_cast_20 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_5(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_4: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_4 = duration_cast_21 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        return (*this).count_;
    }
    pub unsafe fn operator_inc_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1__;
        (*this).count_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_5: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_5 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
    pub unsafe fn min() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_6: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_6 = std_chrono_duration_values_long_::min()
                    )),
                );
                __v
            }
        };
    }
    pub unsafe fn max() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_7: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_7 = std_chrono_duration_values_long_::max()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_8: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_8 = duration_cast_22 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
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
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_3(this: *mut Self, count: LvalueRef<Const<u32>>) {
        let count = count.as_ptr() as *const u32;
        (&raw mut (*this).count_).write((*count) as i64);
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
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        return (*this).count_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_86400__1__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_86400__1__;
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_86400__1__ {
        return {
            temporary!(__tmp_9: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_9 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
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
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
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
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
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
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d =  d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__  ; (&raw mut (*this).since_epoch_).write(  * d   ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ; return ( * this ) . since_epoch_ ;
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
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        (&raw mut (*this).since_epoch_).write(*d);
    }
    pub unsafe fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1__ {
        let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
        return (*this).since_epoch_;
    }
    pub unsafe fn min()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_10: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_10 = std_chrono_duration_long__std_ratio_1__1__::min ( ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn max()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_11: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_11 = std_chrono_duration_long__std_ratio_1__1__::max ( ) ) )) ;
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
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (&raw mut (*this).since_epoch_).write(*d);
    }
    pub unsafe fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_86400__1__ {
        let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
        return (*this).since_epoch_;
    }    pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__ >>, ) -> LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >{
        let this =  this.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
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
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (&raw mut (*this).since_epoch_).write(*d);
    }
    pub unsafe fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_86400__1__ {
        let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
        return (*this).since_epoch_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_values_long_ {
    __empty: EmptyObject,
}
impl std_chrono_duration_values_long_ {
    pub unsafe fn zero() -> i64 {
        return 0_i64;
    }
    pub unsafe fn max() -> i64 {
        return <i64>::MAX;
    }
    pub unsafe fn min() -> i64 {
        return -9223372036854775808 as i64;
    }
}
pub unsafe fn duration_cast_23(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_12: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_12 = if (1000000000 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1000000000 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((1000000000 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_18(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_13: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_13 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1000000000 as i64) as i64)
                    } else {
                        if (1000000000 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1000000000 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_22(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_14: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_14 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60 as i64) as i64)
                    } else {
                        if (60 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((60 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_19(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    return {
        temporary!(__tmp_15: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_15 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60 as i64) as i64)
                    } else {
                        if (60 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((60 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_20(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_16: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_16 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((86400 as i64) as i64)
                    } else {
                        if (86400 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((86400 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_24(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_17: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_17 = if (86400 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((86400 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((86400 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_25(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_18: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_18 = if (60 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((60 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((60 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_21(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_19: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_19 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((3600 as i64) as i64)
                    } else {
                        if (3600 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((3600 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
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
pub unsafe fn operator_add_26(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_21: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_22: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_20: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_20 = (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_21 = *a)))),
                    )) + (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_22 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_27(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_24: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_25: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_23: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_23 = (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_24 = *a)))),
                    )) + (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_25 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_28(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_27: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_28: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_26: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_26 = (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_27 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_28 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_29(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_30: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_31: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_29: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_29 = (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_30 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_31 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_eq_30(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_32: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_33: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_32 = *a))),
        ))) == (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_33 = *b))),
        )))
    };
}
pub unsafe fn operator_cmp_31(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_34: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_35: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_34 = *a))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_35 = *b))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_32(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_36: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_37: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_36,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                        &raw mut __tmp_36,
                        LvalueRef::bind(a)
                    )
                ))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_37 = *b))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_33(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_38: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_39: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_38,
                    std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(
                        &raw mut __tmp_38,
                        LvalueRef::bind(a)
                    )
                ))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_39 = *b))),
            ))),
        ))
    };
}
pub unsafe fn floor_34(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let mut t: std_chrono_duration_long__std_ratio_86400__1__ =
        duration_cast_24(LvalueRef::bind(d));
    if libcc2rs::is_gt({
        let _a: *const std_chrono_duration_long__std_ratio_86400__1__ = &t;
        operator_cmp_32(LvalueRef::bind(_a), LvalueRef::bind(d))
    }) {
        return {
            temporary!(__tmp_40: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_40 = (std_chrono_duration_long__std_ratio_86400__1__::count(
                            LvalueRef::bind(&raw const t),
                        )) - (1_i64)
                    )),
                );
                __v
            }
        };
    }
    return t;
}
pub unsafe fn floor_35(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    return {
        temporary!(__tmp_42: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_41: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_41 =   { temporary!(__tmp_42 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); floor_34 ( LvalueRef ::bind ( & mut __tmp_42 ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_add_36(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_44: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_43: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_43 =   { temporary!(__tmp_44 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_26 ( LvalueRef ::bind ( & mut __tmp_44 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_add_37(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ {
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_46: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_45: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_45 =   { temporary!(__tmp_46 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_27 ( LvalueRef ::bind ( & mut __tmp_46 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_38(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_48: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_47: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_47 =   { temporary!(__tmp_48 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_sub_28 ( LvalueRef ::bind ( & mut __tmp_48 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_39(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ {
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_50: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_49: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_49 =   { temporary!(__tmp_50 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_sub_29 ( LvalueRef ::bind ( & mut __tmp_50 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_40(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    return {
        temporary!(__tmp_51: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_52: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_51 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_52 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_sub_28(
                LvalueRef::bind(&mut __tmp_51),
                LvalueRef::bind(&mut __tmp_52),
            )
        }
    };
}
pub unsafe fn operator_eq_41(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    return {
        temporary!(__tmp_53: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_54: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_53 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_54 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_30(
                LvalueRef::bind(&mut __tmp_53),
                LvalueRef::bind(&mut __tmp_54),
            )
        }
    };
}
pub unsafe fn operator_cmp_42(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    return {
        temporary!(__tmp_55: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_56: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_55 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_56 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_cmp_31(
                LvalueRef::bind(&mut __tmp_55),
                LvalueRef::bind(&mut __tmp_56),
            )
        }
    };
}
pub unsafe fn operator_cmp_43(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    return {
        temporary!(__tmp_57: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_58: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_57 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_58 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_cmp_33(
                LvalueRef::bind(&mut __tmp_57),
                LvalueRef::bind(&mut __tmp_58),
            )
        }
    };
}
pub unsafe fn __read_clock_44(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let mut time: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime(id, &mut time as *mut ::libc::timespec);
    return {
        temporary!(__tmp_59: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_59 = ((time.tv_sec as i64) * (1000000000_i64)) + (time.tv_nsec)
                )),
            );
            __v
        }
    };
}
pub static mut is_steady_45: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_system_clock {
    __empty: EmptyObject,
}
impl std_chrono_system_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_60: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_60 = __read_clock_44 ( libc::CLOCK_REALTIME , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        return {
            temporary!(__tmp_62: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_61: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_61 = {
                        temporary!(__tmp_62 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) );
                        duration_cast_23(LvalueRef::bind(&mut __tmp_62))
                    }
                ))),
            )) as ::libc::time_t
        };
    }    pub unsafe fn from_time_t ( mut t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_64: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_63: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_63, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_63, LvalueRef::bind(temporary!(__tmp_64, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_64, LvalueRef::bind(& *(&raw const t ).cast::<i64>() )) ) )) ) )) ;
                __v
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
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
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) {
        (&raw mut (*this).data_).write(if (first) == (last) {
            std::ptr::null()
        } else {
            &(*first) as *const libc::c_char
        });
        (&raw mut (*this).size_).write(
            (((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize,
        );
    }
}
pub static mut npos_46: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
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
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<libc::c_char>> {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        if (pos) > ((*this).size_) {
            std::process::abort();
        }
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if (n) < (((*this).size_).wrapping_sub(pos)) {
                    n
                } else {
                    ((*this).size_).wrapping_sub(pos)
                },
            );
            __v
        };
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_47(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_47(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub unsafe fn find_45(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        'loop_: while (pos) < ((*this).size_) {
            'for_body: {
                if char_traits_eq_48(
                    LvalueRef::bind(&(*(*this).data_.offset((pos) as isize))),
                    LvalueRef::bind(&c),
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_65: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_65 = 0 as libc::c_char);
                char_traits_eq_48(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_65),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
impl Default for std_basic_string_view_char__std_char_traits_char__ {
    fn default() -> Self {
        unsafe {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: std::ptr::null(),
                size_: 0_usize,
            }
        }
    }
}
pub unsafe fn operator_eq_49(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_eq_50(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_cmp_51(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_runtime_error,
            __base
        ) as *const std_exception))
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_ptr() as *mut std_runtime_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_runtime_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_runtime_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_runtime_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std_error_category {
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_error_category, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_error_category),
    pub __destroy: unsafe fn(*mut std_error_category),
    pub name: unsafe fn(LvalueRef<Const<std_error_category>>) -> *const libc::c_char,
    pub message: unsafe fn(LvalueRef<Const<std_error_category>>, *mut Vec<libc::c_char>, i32),
    pub default_error_condition:
        unsafe fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        LvalueRef<Const<std_error_code>>,
        i32,
    ) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .name;
        __f(this)
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .message;
        __f(this, __a0, __a1)
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub unsafe fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_8;
        __f(this, __a0, __a1)
    }
    pub unsafe fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl std_error_category {
    unsafe fn delete_virtual(__p: *mut std_error_category) {
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    unsafe fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_ptr() as *mut std_error_category;
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) == (other);
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(this), &(other)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_condition {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_condition {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_condition;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_condition;
        std_error_condition::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((generic_category_53()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_condition;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_condition;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_condition;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_condition;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        unsafe {
            std_error_condition {
                value_: 0,
                category_: ((generic_category_53()).as_ptr() as *const std_error_category),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_code {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_code {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_code;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_code;
        std_error_code::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((system_category_54()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_code;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_code;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_code;
        return {
            let _code: i32 = (*this).value_;
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                _code,
            )
        };
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_code;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_code;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_54()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_55(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_condition;
    let b = b.as_ptr() as *const std_error_condition;
    return ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            (std_error_condition::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category;
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_condition::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_condition::value(LvalueRef::bind(&raw const (*b)))));
}
impl std_error_category {
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_category;
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(&raw mut __v, code, LvalueRef::bind(&(*this)));
            __v
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let condition = condition.as_ptr() as *const std_error_condition;
        return {
            temporary!(__tmp_66: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_66 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_55(LvalueRef::bind(&mut __tmp_66), LvalueRef::bind(condition))
            }
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let code = code.as_ptr() as *const std_error_code;
        return (std_error_category::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(
                (std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category,
            ),
        )) && ((std_error_code::value(LvalueRef::bind(&raw const (*code)))) == (condition));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_generic_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_generic_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_generic_category,
                __base
            )
                as *const std___cpp2rust_generic_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_generic_category,
                    __base
                ) as *const std___cpp2rust_generic_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_generic_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_generic_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_generic_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_generic_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        return c"generic".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        __return.write({
            let mut __tmp_67 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_67,
                (0..).take_while(|&i| *(__tmp_67).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_system_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_system_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_system_category,
                __base
            )
                as *const std___cpp2rust_system_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_system_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
        )
    }
}
impl std___cpp2rust_system_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_system_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_system_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        return c"system".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        __return.write({
            let mut __tmp_68 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_68,
                (0..).take_while(|&i| *(__tmp_68).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        let mut known: bool = ((code) >= (0))
            && ((code) <= (libc::EHWPOISON))
            && ((code) != (41))
            && ((code) != (58));
        if known {
            return {
                let mut __v: std_error_condition = ZeroInitialization::zero_init();
                std_error_condition::constructor_2(
                    &raw mut __v,
                    code,
                    LvalueRef::bind((generic_category_53()).as_ptr() as *const std_error_category),
                );
                __v
            };
        }
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(
                &raw mut __v,
                code,
                LvalueRef::bind(&(*this).__base),
            );
            __v
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub unsafe fn generic_category_53() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_56);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_56)).__base);
}
pub unsafe fn system_category_54() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_57);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_57)).__base);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_system_error {
    pub __base: std_runtime_error,
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
}
impl std_system_error {
    unsafe fn delete_virtual(__p: *mut std_system_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_ptr() as *mut std_system_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_error_code) {
        {
            temporary!(__tmp_69: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_69,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_69,)
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut code: std_error_code,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        {
            temporary!(__tmp_71: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_70 = {
                        let mut __s = {
                            let mut __tmp2 = (*what).clone();
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c": ".as_ptr(),
                                (0..).position(|i| *(c": ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        };
                        __s.append_chars(
                            (*temporary!(
                                __tmp_71,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_71,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_72: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_72 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        std_system_error::constructor_1(this, {
            let mut __v: std_error_code = ZeroInitialization::zero_init();
            std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
            __v
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_system_error::constructor_2(
            this,
            {
                let mut __v: std_error_code = ZeroInitialization::zero_init();
                std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                __v
            },
            LvalueRef::bind(what),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        {
            temporary!(__tmp_73: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_73 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_system_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.as_ptr() as *const std_system_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_ptr() as *mut std_system_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_56: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_56),
                ))
            });
            __static
        }
    });
static mut category_57: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_57),
                ))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_local_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_last_spec {
    __empty: EmptyObject,
}
pub static mut last_58: std::cell::LazyCell<std_chrono_last_spec> =
    std::cell::LazyCell::new(|| unsafe { <std_chrono_last_spec>::default() });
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
        (&raw mut (*this).value_).write(value as u8);
    }
    pub unsafe fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_chrono_day;
        return (*this).value_ as u32;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_day;
        return (((*this).value_ as i32) >= (1)) && (((*this).value_ as i32) <= (31));
    }
    pub unsafe fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_ptr() as *mut std_chrono_day;
        return LvalueRef::bind({
            temporary!(__tmp_75: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_74: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_74,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_74,
                        LvalueRef::bind(temporary!(__tmp_75 = 1))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_74),
                )
            })
            .as_ptr() as *mut std_chrono_day))
        });
    }
    pub unsafe fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_ptr() as *mut std_chrono_day;
        return LvalueRef::bind({
            temporary!(__tmp_77: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_76: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_76,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_76,
                        LvalueRef::bind(temporary!(__tmp_77 = 1))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_76),
                )
            })
            .as_ptr() as *mut std_chrono_day))
        });
    }
    pub unsafe fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_ptr() as *mut std_chrono_day;
        let mut old: std_chrono_day = *this;
        {
            temporary!(__tmp_79: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_78: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_78,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_78,
                        LvalueRef::bind(temporary!(__tmp_79 = 1))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_78),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_ptr() as *mut std_chrono_day;
        let mut old: std_chrono_day = *this;
        {
            temporary!(__tmp_81: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_80: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_80,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_80,
                        LvalueRef::bind(temporary!(__tmp_81 = 1))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_80),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_day> {
        let this = this.as_ptr() as *mut std_chrono_day;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (*this).value_ = std_chrono_day::__add(
            (*this).value_ as u32,
            std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(&raw const (*n))),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_day> {
        let this = this.as_ptr() as *mut std_chrono_day;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (*this).value_ = std_chrono_day::__add(
            (*this).value_ as u32,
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
        let this = this.as_ptr() as *const std_chrono_day;
        let other = other.as_ptr() as *const std_chrono_day;
        return ((*this).value_ as i32) == ((*other).value_ as i32);
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_day>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_chrono_day;
        let other = other.as_ptr() as *const std_chrono_day;
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).value_ as i32),
            &((*other).value_ as i32),
        ));
    }
    unsafe fn __add(mut value: u32, mut n: i64) -> u8 {
        return ((value as i64) + (n)) as u8;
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
        (&raw mut (*this).value_).write(value as u8);
    }
    pub unsafe fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_chrono_month;
        return (*this).value_ as u32;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_month;
        return (((*this).value_ as i32) >= (1)) && (((*this).value_ as i32) <= (12));
    }
    pub unsafe fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = this.as_ptr() as *mut std_chrono_month;
        return LvalueRef::bind({
            temporary!(__tmp_83: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_82: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_82,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_82,
                        LvalueRef::bind(temporary!(__tmp_83 = 1))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_82),
                )
            })
            .as_ptr() as *mut std_chrono_month))
        });
    }
    pub unsafe fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = this.as_ptr() as *mut std_chrono_month;
        return LvalueRef::bind({
            temporary!(__tmp_85: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_84: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_84,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_84,
                        LvalueRef::bind(temporary!(__tmp_85 = 1))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_84),
                )
            })
            .as_ptr() as *mut std_chrono_month))
        });
    }
    pub unsafe fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_ptr() as *mut std_chrono_month;
        let mut old: std_chrono_month = *this;
        {
            temporary!(__tmp_87: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_86: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_86,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_86,
                        LvalueRef::bind(temporary!(__tmp_87 = 1))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_86),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_ptr() as *mut std_chrono_month;
        let mut old: std_chrono_month = *this;
        {
            temporary!(__tmp_89: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_88: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_88,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_88,
                        LvalueRef::bind(temporary!(__tmp_89 = 1))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_88),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_month> {
        let this = this.as_ptr() as *mut std_chrono_month;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this).value_ = std_chrono_month::__add(
            (*this).value_ as u32,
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
        let this = this.as_ptr() as *mut std_chrono_month;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this).value_ = std_chrono_month::__add(
            (*this).value_ as u32,
            -((std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                &raw const (*n),
            ))) % (12_i64)),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_month;
        let other = other.as_ptr() as *const std_chrono_month;
        return ((*this).value_ as i32) == ((*other).value_ as i32);
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_chrono_month;
        let other = other.as_ptr() as *const std_chrono_month;
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).value_ as i32),
            &((*other).value_ as i32),
        ));
    }
    unsafe fn __add(mut value: u32, mut n: i64) -> u8 {
        let mut month: i64 = (((value as i64) + ((n) % (12_i64))) - (1_i64)) % (12_i64);
        return ((if (month) < (0_i64) {
            (month) + (12_i64)
        } else {
            month
        }) + (1_i64)) as u8;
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
        (&raw mut (*this).value_).write(value as i16);
    }
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_chrono_year;
        return (*this).value_ as i32;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year;
        return ((*this).value_ as i32) != (-32768_i32);
    }
    pub unsafe fn operator_pos(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year;
        return *this;
    }
    pub unsafe fn operator_neg(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year;
        return {
            let mut __v: std_chrono_year = ZeroInitialization::zero_init();
            std_chrono_year::constructor_2(&raw mut __v, -((*this).value_ as i32));
            __v
        };
    }
    pub unsafe fn is_leap(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year;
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
        let this = this.as_ptr() as *mut std_chrono_year;
        return LvalueRef::bind({
            temporary!(__tmp_91: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_90: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_90,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_90,
                        LvalueRef::bind(temporary!(__tmp_91 = 1))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_90),
                )
            })
            .as_ptr() as *mut std_chrono_year))
        });
    }
    pub unsafe fn operator_dec_11(this: LvalueRef<Self>) -> LvalueRef<std_chrono_year> {
        let this = this.as_ptr() as *mut std_chrono_year;
        return LvalueRef::bind({
            temporary!(__tmp_93: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_92: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_92,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_92,
                        LvalueRef::bind(temporary!(__tmp_93 = 1))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_92),
                )
            })
            .as_ptr() as *mut std_chrono_year))
        });
    }
    pub unsafe fn operator_post_inc_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_ptr() as *mut std_chrono_year;
        let mut old: std_chrono_year = *this;
        {
            temporary!(__tmp_95: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_94: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_94,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_94,
                        LvalueRef::bind(temporary!(__tmp_95 = 1))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_94),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_13(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_ptr() as *mut std_chrono_year;
        let mut old: std_chrono_year = *this;
        {
            temporary!(__tmp_97: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_96: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_96,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_96,
                        LvalueRef::bind(temporary!(__tmp_97 = 1))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_96),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year> {
        let this = this.as_ptr() as *mut std_chrono_year;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this).value_ = (((*this).value_ as i64)
            + (std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                &raw const (*n),
            )))) as i16;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year> {
        let this = this.as_ptr() as *mut std_chrono_year;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this).value_ = (((*this).value_ as i64)
            - (std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                &raw const (*n),
            )))) as i16;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_year;
        let other = other.as_ptr() as *const std_chrono_year;
        return ((*this).value_ as i32) == ((*other).value_ as i32);
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_chrono_year;
        let other = other.as_ptr() as *const std_chrono_year;
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).value_ as i32),
            &((*other).value_ as i32),
        ));
    }
}
pub unsafe fn operator_add_59(
    a: LvalueRef<Const<std_chrono_year>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year {
    let a = a.as_ptr() as *const std_chrono_year;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        let mut __v: std_chrono_year = ZeroInitialization::zero_init();
        std_chrono_year::constructor_2(
            &raw mut __v,
            ((std_chrono_year::to_i32(LvalueRef::bind(&raw const (*a))) as i64)
                + (std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                    &raw const (*n),
                )))) as i32,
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
        (&raw mut (*this).value_).write(if (value) == (7_u32) { 0_u32 } else { value } as u8);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
        (&raw mut (*this).value_).write({ temporary!(__tmp_98: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());std_chrono_weekday::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_98 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) } );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
        (&raw mut (*this).value_).write({ temporary!(__tmp_99: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());std_chrono_weekday::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_99 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) } );
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_weekday;
        return ((*this).value_ as i32) <= (6);
    }
    pub unsafe fn c_encoding(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_chrono_weekday;
        return (*this).value_ as u32;
    }
    pub unsafe fn iso_encoding(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_chrono_weekday;
        return if ((*this).value_ as i32) == (0) {
            7
        } else {
            (*this).value_ as i32
        } as u32;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_weekday>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_weekday;
        let other = other.as_ptr() as *const std_chrono_weekday;
        return ((*this).value_ as i32) == ((*other).value_ as i32);
    }
    pub unsafe fn operator_inc_9(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        return LvalueRef::bind({
            temporary!(__tmp_101: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_100: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_100,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_100,
                        LvalueRef::bind(temporary!(__tmp_101 = 1))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_100),
                )
            })
            .as_ptr() as *mut std_chrono_weekday))
        });
    }
    pub unsafe fn operator_dec_10(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        return LvalueRef::bind({
            temporary!(__tmp_103: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_102: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_102,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_102,
                        LvalueRef::bind(temporary!(__tmp_103 = 1))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_102),
                )
            })
            .as_ptr() as *mut std_chrono_weekday))
        });
    }
    pub unsafe fn operator_post_inc_11(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        let mut old: std_chrono_weekday = *this;
        {
            temporary!(__tmp_105: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_104: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_104,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_104,
                        LvalueRef::bind(temporary!(__tmp_105 = 1))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_104),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        let mut old: std_chrono_weekday = *this;
        {
            temporary!(__tmp_107: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_106: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_106,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_106,
                        LvalueRef::bind(temporary!(__tmp_107 = 1))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_106),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (*this).value_ = std_chrono_weekday::__of(
            (((*this).value_ as i64) - (4_i64))
                + ((std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                    &raw const (*n),
                ))) % (7_i64)),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        return LvalueRef::bind({
            temporary!(__tmp_109: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_108: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_108,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                        &raw mut __tmp_108,
                        LvalueRef::bind(temporary!(
                            __tmp_109 = -((std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*n)),
                            )) % (7_i64))
                        ))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_108),
                )
            })
            .as_ptr() as *mut std_chrono_weekday))
        });
    }
    unsafe fn __of(mut n: i64) -> u8 {
        let day: i64 = ((n) + (4_i64)) % (7_i64);
        return if (day) < (0_i64) {
            (day) + (7_i64)
        } else {
            day
        } as u8;
    }
}
pub unsafe fn operator_sub_60(
    a: LvalueRef<Const<std_chrono_weekday>>,
    b: LvalueRef<Const<std_chrono_weekday>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.as_ptr() as *const std_chrono_weekday;
    let b = b.as_ptr() as *const std_chrono_weekday;
    return {
        temporary!(__tmp_110: u32 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_3(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_110 =
                        (((std_chrono_weekday::c_encoding(LvalueRef::bind(&raw const (*a)),))
                            .wrapping_add(7_u32))
                        .wrapping_sub(std_chrono_weekday::c_encoding(LvalueRef::bind(
                            &raw const (*b)
                        ),)))
                        .wrapping_rem(7_u32)
                )),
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
        let day = day.as_ptr() as *const std_chrono_weekday;
        (&raw mut (*this).weekday_).write(*day);
        (&raw mut (*this).index_).write(index as u8);
    }
    pub unsafe fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.as_ptr() as *const std_chrono_weekday_indexed;
        return (*this).weekday_;
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_chrono_weekday_indexed;
        return (*this).index_ as u32;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_weekday_indexed;
        return (std_chrono_weekday::ok(LvalueRef::bind(&raw const (*this).weekday_)))
            && (((*this).index_ as i32) >= (1))
            && (((*this).index_ as i32) <= (5));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_weekday_indexed>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_weekday_indexed;
        let _a0 = _a0.as_ptr() as *const std_chrono_weekday_indexed;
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
        let day = day.as_ptr() as *const std_chrono_weekday;
        (&raw mut (*this).weekday_).write(*day);
    }
    pub unsafe fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.as_ptr() as *const std_chrono_weekday_last;
        return (*this).weekday_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_weekday_last;
        return std_chrono_weekday::ok(LvalueRef::bind(&raw const (*this).weekday_));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_weekday_last>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_weekday_last;
        let _a0 = _a0.as_ptr() as *const std_chrono_weekday_last;
        return {
            let _other: *const std_chrono_weekday = &(*_a0).weekday_;
            std_chrono_weekday::operator_eq(
                LvalueRef::bind(&raw const (*this).weekday_),
                LvalueRef::bind(_other),
            )
        };
    }
}
impl std_chrono_weekday {
    pub unsafe fn operator_index_15(
        this: LvalueRef<Const<Self>>,
        mut index: u32,
    ) -> std_chrono_weekday_indexed {
        let this = this.as_ptr() as *const std_chrono_weekday;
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
        let this = this.as_ptr() as *const std_chrono_weekday;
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
        let m = m.as_ptr() as *const std_chrono_month;
        (&raw mut (*this).month_).write(*m);
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_month_day_last;
        return (*this).month_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_month_day_last;
        return std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_month_day_last>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_month_day_last;
        let _a0 = _a0.as_ptr() as *const std_chrono_month_day_last;
        return {
            let _other: *const std_chrono_month = &(*_a0).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month_day_last>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_chrono_month_day_last;
        let other = other.as_ptr() as *const std_chrono_month_day_last;
        return {
            let _other: *const std_chrono_month = &(*other).month_;
            std_chrono_month::operator_cmp(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        };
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
        let y = y.as_ptr() as *const std_chrono_year;
        let m = m.as_ptr() as *const std_chrono_month;
        (&raw mut (*this).year_).write(*y);
        (&raw mut (*this).month_).write(*m);
    }
    pub unsafe fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year_month;
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_year_month;
        return (*this).month_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month;
        return (std_chrono_year::ok(LvalueRef::bind(&raw const (*this).year_)))
            && (std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month;
        let _a0 = _a0.as_ptr() as *const std_chrono_year_month;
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
        let this = this.as_ptr() as *const std_chrono_year_month;
        let other = other.as_ptr() as *const std_chrono_year_month;
        return if !({
            let _other: *const std_chrono_year = &(*other).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) {
            {
                let _other: *const std_chrono_year = &(*other).year_;
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(&raw const (*this).year_),
                    LvalueRef::bind(_other),
                )
            }
        } else {
            {
                let _other: *const std_chrono_month = &(*other).month_;
                std_chrono_month::operator_cmp(
                    LvalueRef::bind(&raw const (*this).month_),
                    LvalueRef::bind(_other),
                )
            }
        };
    }
}
pub unsafe fn operator_add_61(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: i64 = {
        temporary!(__tmp_111: std_chrono_month = ZeroInitialization::zero_init());
        ((std_chrono_month::to_u32(LvalueRef::bind(
            &(*(temporary!(
                __tmp_111 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
            ))),
        )) as i64)
            - (1_i64))
            + (std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                &raw const (*n),
            )))
    };
    let y: i64 = if (m) >= (0_i64) {
        (m) / (12_i64)
    } else {
        -(((11_i64) - (m)) / (12_i64))
    };
    return {
        temporary!(__tmp_113: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_112: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_114: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month = ZeroInitialization::zero_init();
            std_chrono_year_month::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_112,
                    std_chrono_year::constructor_2(
                        &raw mut __tmp_112,
                        ((std_chrono_year::to_i32(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_113 =
                                    std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                            )))
                        ),) as i64)
                            + (y)) as i32
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_114,
                    std_chrono_month::constructor_2(
                        &raw mut __tmp_114,
                        (((m) - ((y) * (12_i64))) + (1_i64)) as u32
                    )
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_62(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_116: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_115: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_117: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month = ZeroInitialization::zero_init();
            std_chrono_year_month::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_115 = {
                        temporary!(
                            __tmp_116 =
                                std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                        );
                        operator_add_59(LvalueRef::bind(&mut __tmp_116), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_117 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_63(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_119: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_118: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month = a;
            temporary!(
                __tmp_118,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_118,
                    LvalueRef::bind(temporary!(
                        __tmp_119 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_61(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_118))
        }
    };
}
pub unsafe fn operator_sub_64(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_121: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_120: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month = a;
            temporary!(
                __tmp_120,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_120,
                    LvalueRef::bind(temporary!(
                        __tmp_121 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_62(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_120))
        }
    };
}
impl std_chrono_year_month {
    pub unsafe fn operator_add_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_ptr() as *mut std_chrono_year_month;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month = &(*this);
            operator_add_61(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month {
    pub unsafe fn operator_sub_assign_7(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_ptr() as *mut std_chrono_year_month;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month = &(*this);
            operator_sub_63(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month {
    pub unsafe fn operator_add_assign_8(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_ptr() as *mut std_chrono_year_month;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month = &(*this);
            operator_add_62(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month {
    pub unsafe fn operator_sub_assign_9(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_ptr() as *mut std_chrono_year_month;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month = &(*this);
            operator_sub_64(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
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
        let y = y.as_ptr() as *const std_chrono_year;
        let m = m.as_ptr() as *const std_chrono_month;
        let d = d.as_ptr() as *const std_chrono_day;
        (&raw mut (*this).year_).write(*y);
        (&raw mut (*this).month_).write(*m);
        (&raw mut (*this).day_).write(*d);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
        this.write ( { temporary!(__tmp_123: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());temporary!(__tmp_122: std_chrono_year_month_day = ZeroInitialization::zero_init());  * (temporary!(__tmp_122 = std_chrono_year_month_day::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_123 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) ) )   } ) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
        this.write ( { temporary!(__tmp_125: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());temporary!(__tmp_124: std_chrono_year_month_day = ZeroInitialization::zero_init());  * (temporary!(__tmp_124 = std_chrono_year_month_day::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_125 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) ) )   } ) ;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_year_month_day_last>>,
    ) {
        let date = date.as_ptr() as *const std_chrono_year_month_day_last;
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
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        return (*this).month_;
    }
    pub unsafe fn day(this: LvalueRef<Const<Self>>) -> std_chrono_day {
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        return (*this).day_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_day;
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
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        let m: i64 = std_chrono_month::to_u32(LvalueRef::bind(&raw const (*this).month_)) as i64;
        let y: i64 = (std_chrono_year::to_i32(LvalueRef::bind(&raw const (*this).year_)) as i64)
            - ((if (m) <= (2_i64) { 1 } else { 0 }) as i64);
        let era: i64 = (if (y) >= (0_i64) { y } else { (y) - (399_i64) }) / (400_i64);
        let of_era: i64 = (y) - ((era) * (400_i64));
        let of_year: i64 = (((((153_i64)
            * (if (m) > (2_i64) {
                (m) - (3_i64)
            } else {
                (m) + (9_i64)
            }))
            + (2_i64))
            / (5_i64))
            + (std_chrono_day::to_u32(LvalueRef::bind(&raw const (*this).day_)) as i64))
            - (1_i64);
        let n: i64 =
            ((((of_era) * (365_i64)) + ((of_era) / (4_i64))) - ((of_era) / (100_i64))) + (of_year);
        return {
            temporary!(__tmp_127: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_126: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_126, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(&raw mut __tmp_126, LvalueRef::bind(temporary!(__tmp_127 =   (   (   ( era ) * ( 146097_i64 )   ) + ( n )   ) - ( 719468_i64 )   ) )) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____15(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        return {
            temporary!(__tmp_129: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_128: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_128 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_129 = std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_day>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        let _a0 = _a0.as_ptr() as *const std_chrono_year_month_day;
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
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        let other = other.as_ptr() as *const std_chrono_year_month_day;
        if !({
            let _other: *const std_chrono_year = &(*other).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) {
            return {
                let _other: *const std_chrono_year = &(*other).year_;
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(&raw const (*this).year_),
                    LvalueRef::bind(_other),
                )
            };
        }
        if !({
            let _other: *const std_chrono_month = &(*other).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        }) {
            return {
                let _other: *const std_chrono_month = &(*other).month_;
                std_chrono_month::operator_cmp(
                    LvalueRef::bind(&raw const (*this).month_),
                    LvalueRef::bind(_other),
                )
            };
        }
        return {
            let _other: *const std_chrono_day = &(*other).day_;
            std_chrono_day::operator_cmp(
                LvalueRef::bind(&raw const (*this).day_),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn __last(
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
    ) -> u32 {
        let y = y.as_ptr() as *const std_chrono_year;
        let m = m.as_ptr() as *const std_chrono_month;
        let n: u32 = std_chrono_month::to_u32(LvalueRef::bind(&raw const (*m)));
        if (n) == (2_u32) {
            return if std_chrono_year::is_leap(LvalueRef::bind(&raw const (*y))) {
                29
            } else {
                28
            } as u32;
        }
        return if ((n) == (4_u32)) || ((n) == (6_u32)) || ((n) == (9_u32)) || ((n) == (11_u32)) {
            30
        } else {
            31
        } as u32;
    }
    unsafe fn __of(mut n: i64) -> std_chrono_year_month_day {
        n += 719468_i64;
        let era: i64 = (if (n) >= (0_i64) {
            n
        } else {
            (n) - (146096_i64)
        }) / (146097_i64);
        let of_era: i64 = (n) - ((era) * (146097_i64));
        let y: i64 = ((((of_era) - ((of_era) / (1460_i64))) + ((of_era) / (36524_i64)))
            - ((of_era) / (146096_i64)))
            / (365_i64);
        let of_year: i64 = (of_era) - ((((365_i64) * (y)) + ((y) / (4_i64))) - ((y) / (100_i64)));
        let m: i64 = (((5_i64) * (of_year)) + (2_i64)) / (153_i64);
        let d: i64 = ((of_year) - ((((153_i64) * (m)) + (2_i64)) / (5_i64))) + (1_i64);
        return {
            temporary!(__tmp_130: std_chrono_year = ZeroInitialization::zero_init());
            temporary!(__tmp_131: std_chrono_month = ZeroInitialization::zero_init());
            temporary!(__tmp_132: std_chrono_day = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
                std_chrono_year_month_day::constructor_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_130,
                        std_chrono_year::constructor_2(
                            &raw mut __tmp_130,
                            (((y) + ((era) * (400_i64)))
                                + ((if (m) >= (10_i64) { 1 } else { 0 }) as i64))
                                as i32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_131,
                        std_chrono_month::constructor_2(
                            &raw mut __tmp_131,
                            if (m) < (10_i64) {
                                (m) + (3_i64)
                            } else {
                                (m) - (9_i64)
                            } as u32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_132,
                        std_chrono_day::constructor_2(&raw mut __tmp_132, d as u32)
                    )),
                );
                __v
            }
        };
    }
}
pub unsafe fn operator_add_65(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month_day;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: std_chrono_year_month = {
        temporary!(__tmp_134: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_135: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_133: std_chrono_year_month = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_133,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_133,
                    LvalueRef::bind(temporary!(
                        __tmp_134 =
                            std_chrono_year_month_day::year(LvalueRef::bind(&raw const (*a)),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_135 =
                            std_chrono_year_month_day::month(LvalueRef::bind(&raw const (*a)),)
                    ))
                )
            );
            operator_add_61(LvalueRef::bind(&mut __tmp_133), LvalueRef::bind(n))
        }
    };
    return {
        temporary!(__tmp_136: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_137: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_138: std_chrono_day = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_136 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_137 = std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_138 = std_chrono_year_month_day::day(LvalueRef::bind(&raw const (*a)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_66(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month_day;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_140: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_139: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_141: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_142: std_chrono_day = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_139 = {
                        temporary!(
                            __tmp_140 =
                                std_chrono_year_month_day::year(LvalueRef::bind(&raw const (*a)),)
                        );
                        operator_add_59(LvalueRef::bind(&mut __tmp_140), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_141 = std_chrono_year_month_day::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_142 = std_chrono_year_month_day::day(LvalueRef::bind(&raw const (*a)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_67(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month_day;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_144: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_143: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_day = a;
            temporary!(
                __tmp_143,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_143,
                    LvalueRef::bind(temporary!(
                        __tmp_144 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_65(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_143))
        }
    };
}
pub unsafe fn operator_sub_68(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month_day;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_146: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_145: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_day = a;
            temporary!(
                __tmp_145,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_145,
                    LvalueRef::bind(temporary!(
                        __tmp_146 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_66(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_145))
        }
    };
}
impl std_chrono_year_month_day {
    pub unsafe fn operator_add_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day = &(*this);
            operator_add_65(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day {
    pub unsafe fn operator_sub_assign_7(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day = &(*this);
            operator_sub_67(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day {
    pub unsafe fn operator_add_assign_8(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day = &(*this);
            operator_add_66(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day {
    pub unsafe fn operator_sub_assign_9(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day = &(*this);
            operator_sub_68(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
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
        let y = y.as_ptr() as *const std_chrono_year;
        let last = last.as_ptr() as *const std_chrono_month_day_last;
        (&raw mut (*this).year_).write(*y);
        (&raw mut (*this).last_).write(*last);
    }
    pub unsafe fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return std_chrono_month_day_last::month(LvalueRef::bind(&raw const (*this).last_));
    }
    pub unsafe fn month_day_last(this: LvalueRef<Const<Self>>) -> std_chrono_month_day_last {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return (*this).last_;
    }
    pub unsafe fn day(this: LvalueRef<Const<Self>>) -> std_chrono_day {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return {
            temporary!(__tmp_147: std_chrono_month = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_day = ZeroInitialization::zero_init();
                std_chrono_day::constructor_2(&raw mut __v, {
                    let _y: *const std_chrono_year = &(*this).year_;
                    temporary!(
                        __tmp_147 = std_chrono_month_day_last::month(LvalueRef::bind(
                            &raw const (*this).last_
                        ),)
                    );
                    std_chrono_year_month_day::__last(
                        LvalueRef::bind(_y),
                        LvalueRef::bind(&mut __tmp_147),
                    )
                });
                __v
            }
        };
    }    pub unsafe fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return {
            temporary!(__tmp_149: std_chrono_month = ZeroInitialization::zero_init());
            temporary!(__tmp_150: std_chrono_day = ZeroInitialization::zero_init());
            temporary!(__tmp_148: std_chrono_year_month_day = ZeroInitialization::zero_init());
            std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_148, std_chrono_year_month_day::constructor_2(&raw mut __tmp_148, LvalueRef::bind(& ( * this ) . year_ ), LvalueRef::bind(temporary!(__tmp_149 = std_chrono_month_day_last::month ( LvalueRef::bind(&raw const ( * this ) . last_ ) , ) ) ), LvalueRef::bind(temporary!(__tmp_150 = std_chrono_year_month_day_last::day ( LvalueRef::bind(this ) , ) ) )) ) ) ) ) , )
        };
    }
    pub unsafe fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____11(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return {
            temporary!(__tmp_152: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_151: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_151 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_152 = std_chrono_year_month_day_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return (std_chrono_year::ok(LvalueRef::bind(&raw const (*this).year_)))
            && (std_chrono_month_day_last::ok(LvalueRef::bind(&raw const (*this).last_)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_day_last>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        let _a0 = _a0.as_ptr() as *const std_chrono_year_month_day_last;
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
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        let other = other.as_ptr() as *const std_chrono_year_month_day_last;
        return if !({
            let _other: *const std_chrono_year = &(*other).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) {
            {
                let _other: *const std_chrono_year = &(*other).year_;
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(&raw const (*this).year_),
                    LvalueRef::bind(_other),
                )
            }
        } else {
            {
                let _other: *const std_chrono_month_day_last = &(*other).last_;
                std_chrono_month_day_last::operator_cmp(
                    LvalueRef::bind(&raw const (*this).last_),
                    LvalueRef::bind(_other),
                )
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_year_month_weekday {
    year_: std_chrono_year,
    month_: std_chrono_month,
    weekday_: std_chrono_weekday_indexed,
}
impl std_chrono_year_month_weekday {
    pub unsafe fn constructor_2(
        this: *mut Self,
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
        day: LvalueRef<Const<std_chrono_weekday_indexed>>,
    ) {
        let y = y.as_ptr() as *const std_chrono_year;
        let m = m.as_ptr() as *const std_chrono_month;
        let day = day.as_ptr() as *const std_chrono_weekday_indexed;
        (&raw mut (*this).year_).write(*y);
        (&raw mut (*this).month_).write(*m);
        (&raw mut (*this).weekday_).write(*day);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
        {
            temporary!(__tmp_153: std_chrono_year_month_day = ZeroInitialization::zero_init());
            temporary!(__tmp_154: std_chrono_weekday = ZeroInitialization::zero_init());
            std_chrono_year_month_weekday::constructor_5(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_153,
                    std_chrono_year_month_day::constructor_3(
                        &raw mut __tmp_153,
                        LvalueRef::bind(date)
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_154,
                    std_chrono_weekday::constructor_3(&raw mut __tmp_154, LvalueRef::bind(date))
                )),
            )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
        {
            temporary!(__tmp_155: std_chrono_year_month_day = ZeroInitialization::zero_init());
            temporary!(__tmp_156: std_chrono_weekday = ZeroInitialization::zero_init());
            std_chrono_year_month_weekday::constructor_5(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_155,
                    std_chrono_year_month_day::constructor_4(
                        &raw mut __tmp_155,
                        LvalueRef::bind(date)
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_156,
                    std_chrono_weekday::constructor_4(&raw mut __tmp_156, LvalueRef::bind(date))
                )),
            )
        };
    }
    pub unsafe fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        return (*this).month_;
    }
    pub unsafe fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        return std_chrono_weekday_indexed::weekday(LvalueRef::bind(&raw const (*this).weekday_));
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        return std_chrono_weekday_indexed::index(LvalueRef::bind(&raw const (*this).weekday_));
    }
    pub unsafe fn weekday_indexed(this: LvalueRef<Const<Self>>) -> std_chrono_weekday_indexed {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        return (*this).weekday_;
    }    pub unsafe fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        let first : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_158: std_chrono_day = ZeroInitialization::zero_init());temporary!(__tmp_157: std_chrono_year_month_day = ZeroInitialization::zero_init());std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_157, std_chrono_year_month_day::constructor_2(&raw mut __tmp_157, LvalueRef::bind(& ( * this ) . year_ ), LvalueRef::bind(& ( * this ) . month_ ), LvalueRef::bind(temporary!(__tmp_158, std_chrono_day::constructor_2(&raw mut __tmp_158, 1_u32 ) ) )) ) ) ) ) , ) } ;
        return {
            temporary!(__tmp_161: std_chrono_weekday = ZeroInitialization::zero_init());
            temporary!(__tmp_162: std_chrono_weekday = ZeroInitialization::zero_init());
            temporary!(__tmp_160: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_159: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_164: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_163: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_159 = {
                        let _t: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & first ;
                        temporary!(
                            __tmp_160 = {
                                temporary!(
                                    __tmp_161 = std_chrono_year_month_weekday::weekday(
                                        LvalueRef::bind(this),
                                    )
                                );
                                temporary!(
                                    __tmp_162,
                                    std_chrono_weekday::constructor_3(
                                        &raw mut __tmp_162,
                                        LvalueRef::bind(&first)
                                    )
                                );
                                operator_sub_60(
                                    LvalueRef::bind(&mut __tmp_161),
                                    LvalueRef::bind(&mut __tmp_162),
                                )
                            }
                        );
                        operator_add_36(LvalueRef::bind(_t), LvalueRef::bind(&mut __tmp_160))
                    }
                );
                temporary!(
                    __tmp_163,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_163,
                        LvalueRef::bind(temporary!(
                            __tmp_164 =
                                ((std_chrono_year_month_weekday::index(LvalueRef::bind(this),)
                                    as i32)
                                    - (1))
                                    * (7)
                        ))
                    )
                );
                operator_add_36(
                    LvalueRef::bind(&mut __tmp_159),
                    LvalueRef::bind(&mut __tmp_163),
                )
            }
        };
    }
    pub unsafe fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____15(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        return {
            temporary!(__tmp_166: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_165: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_165 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_166 = std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        if (!(std_chrono_year::ok(LvalueRef::bind(&raw const (*this).year_))))
            || (!(std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_))))
            || (!(std_chrono_weekday_indexed::ok(LvalueRef::bind(&raw const (*this).weekday_))))
        {
            return false;
        }
        return {
            temporary!(__tmp_169: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_168: std_chrono_year_month_day = ZeroInitialization::zero_init());
            temporary!(__tmp_167: std_chrono_month = ZeroInitialization::zero_init());
            ((std_chrono_year_month_weekday::index(LvalueRef::bind(this))) < (5_u32))
                || ({
                    let __object = & ( * (temporary!(__tmp_167 = std_chrono_year_month_day::month ( LvalueRef::bind(& ( * (temporary!(__tmp_168, std_chrono_year_month_day::constructor_3(&raw mut __tmp_168, LvalueRef::bind(temporary!(__tmp_169 = std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) )) ) ) ) ) , ) ) ) ) ;
                    let _other: *const std_chrono_month = &(*this).month_;
                    std_chrono_month::operator_eq(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(_other),
                    )
                })
        };
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_weekday>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        let _a0 = _a0.as_ptr() as *const std_chrono_year_month_weekday;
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
            let _arg0: *const std_chrono_weekday_indexed = &(*_a0).weekday_;
            std_chrono_weekday_indexed::operator_eq(
                LvalueRef::bind(&raw const (*this).weekday_),
                LvalueRef::bind(_arg0),
            )
        }));
    }
    unsafe fn constructor_5(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_year_month_day>>,
        day: LvalueRef<Const<std_chrono_weekday>>,
    ) {
        let date = date.as_ptr() as *const std_chrono_year_month_day;
        let day = day.as_ptr() as *const std_chrono_weekday;
        (&raw mut (*this).year_).write(std_chrono_year_month_day::year(LvalueRef::bind(
            &raw const (*date),
        )));
        (&raw mut (*this).month_).write(std_chrono_year_month_day::month(LvalueRef::bind(
            &raw const (*date),
        )));
        {
            temporary!(__tmp_170: std_chrono_day = ZeroInitialization::zero_init());
            std_chrono_weekday_indexed::constructor_2(
                &raw mut (*this).weekday_,
                LvalueRef::bind(day),
                (((std_chrono_day::to_u32(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_170 =
                            std_chrono_year_month_day::day(LvalueRef::bind(&raw const (*date)),)
                    ))),
                )))
                .wrapping_sub(1_u32))
                .wrapping_div(7_u32))
                .wrapping_add(1_u32),
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_year_month_weekday_last {
    year_: std_chrono_year,
    month_: std_chrono_month,
    weekday_: std_chrono_weekday_last,
}
impl std_chrono_year_month_weekday_last {
    pub unsafe fn constructor_1(
        this: *mut Self,
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
        day: LvalueRef<Const<std_chrono_weekday_last>>,
    ) {
        let y = y.as_ptr() as *const std_chrono_year;
        let m = m.as_ptr() as *const std_chrono_month;
        let day = day.as_ptr() as *const std_chrono_weekday_last;
        (&raw mut (*this).year_).write(*y);
        (&raw mut (*this).month_).write(*m);
        (&raw mut (*this).weekday_).write(*day);
    }
    pub unsafe fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        return (*this).month_;
    }
    pub unsafe fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        return std_chrono_weekday_last::weekday(LvalueRef::bind(&raw const (*this).weekday_));
    }
    pub unsafe fn weekday_last(this: LvalueRef<Const<Self>>) -> std_chrono_weekday_last {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        return (*this).weekday_;
    }    pub unsafe fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        let last : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_172: std_chrono_month_day_last = ZeroInitialization::zero_init());temporary!(__tmp_171: std_chrono_year_month_day_last = ZeroInitialization::zero_init());std_chrono_year_month_day_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(& ( * (temporary!(__tmp_171, std_chrono_year_month_day_last::constructor_1(&raw mut __tmp_171, LvalueRef::bind(& ( * this ) . year_ ), LvalueRef::bind(temporary!(__tmp_172, std_chrono_month_day_last::constructor_1(&raw mut __tmp_172, LvalueRef::bind(& ( * this ) . month_ )) ) )) ) ) ) ) , ) } ;
        return {
            temporary!(__tmp_174: std_chrono_weekday = ZeroInitialization::zero_init());
            temporary!(__tmp_175: std_chrono_weekday = ZeroInitialization::zero_init());
            temporary!(__tmp_173: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let _t: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & last ;
                temporary!(
                    __tmp_173 = {
                        temporary!(
                            __tmp_174,
                            std_chrono_weekday::constructor_3(
                                &raw mut __tmp_174,
                                LvalueRef::bind(&last)
                            )
                        );
                        temporary!(
                            __tmp_175 =
                                std_chrono_year_month_weekday_last::weekday(LvalueRef::bind(this),)
                        );
                        operator_sub_60(
                            LvalueRef::bind(&mut __tmp_174),
                            LvalueRef::bind(&mut __tmp_175),
                        )
                    }
                );
                operator_sub_38(LvalueRef::bind(_t), LvalueRef::bind(&mut __tmp_173))
            }
        };
    }
    pub unsafe fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____11(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        return {
            temporary!(__tmp_177: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_176: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_176 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_177 = std_chrono_year_month_weekday_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        return (std_chrono_year::ok(LvalueRef::bind(&raw const (*this).year_)))
            && (std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_)))
            && (std_chrono_weekday_last::ok(LvalueRef::bind(&raw const (*this).weekday_)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        let _a0 = _a0.as_ptr() as *const std_chrono_year_month_weekday_last;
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
            let _arg0: *const std_chrono_weekday_last = &(*_a0).weekday_;
            std_chrono_weekday_last::operator_eq(
                LvalueRef::bind(&raw const (*this).weekday_),
                LvalueRef::bind(_arg0),
            )
        }));
    }
}
pub unsafe fn operator_add_69(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.as_ptr() as *const std_chrono_year_month_day_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: std_chrono_year_month = {
        temporary!(__tmp_179: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_180: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_178: std_chrono_year_month = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_178,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_178,
                    LvalueRef::bind(temporary!(
                        __tmp_179 =
                            std_chrono_year_month_day_last::year(LvalueRef::bind(&raw const (*a)),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_180 = std_chrono_year_month_day_last::month(LvalueRef::bind(
                            &raw const (*a)
                        ),)
                    ))
                )
            );
            operator_add_61(LvalueRef::bind(&mut __tmp_178), LvalueRef::bind(n))
        }
    };
    return {
        temporary!(__tmp_181: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_183: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_182: std_chrono_month_day_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day_last = ZeroInitialization::zero_init();
            std_chrono_year_month_day_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_181 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_182,
                    std_chrono_month_day_last::constructor_1(
                        &raw mut __tmp_182,
                        LvalueRef::bind(temporary!(
                            __tmp_183 =
                                std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                        ))
                    )
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_70(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.as_ptr() as *const std_chrono_year_month_day_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_185: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_184: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_187: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_186: std_chrono_month_day_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day_last = ZeroInitialization::zero_init();
            std_chrono_year_month_day_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_184 = {
                        temporary!(
                            __tmp_185 = std_chrono_year_month_day_last::year(LvalueRef::bind(
                                &raw const (*a)
                            ),)
                        );
                        operator_add_59(LvalueRef::bind(&mut __tmp_185), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_186,
                    std_chrono_month_day_last::constructor_1(
                        &raw mut __tmp_186,
                        LvalueRef::bind(temporary!(
                            __tmp_187 = std_chrono_year_month_day_last::month(LvalueRef::bind(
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
pub unsafe fn operator_sub_71(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.as_ptr() as *const std_chrono_year_month_day_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_189: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_188: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_day_last = a;
            temporary!(
                __tmp_188,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_188,
                    LvalueRef::bind(temporary!(
                        __tmp_189 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_69(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_188))
        }
    };
}
pub unsafe fn operator_sub_72(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.as_ptr() as *const std_chrono_year_month_day_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_191: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_190: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_day_last = a;
            temporary!(
                __tmp_190,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_190,
                    LvalueRef::bind(temporary!(
                        __tmp_191 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_70(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_190))
        }
    };
}
impl std_chrono_year_month_day_last {
    pub unsafe fn operator_add_assign_2(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day_last = &(*this);
            operator_add_69(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day_last {
    pub unsafe fn operator_sub_assign_3(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day_last = &(*this);
            operator_sub_71(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day_last {
    pub unsafe fn operator_add_assign_4(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day_last = &(*this);
            operator_add_70(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day_last {
    pub unsafe fn operator_sub_assign_5(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day_last = &(*this);
            operator_sub_72(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_add_73(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: std_chrono_year_month = {
        temporary!(__tmp_193: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_194: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_192: std_chrono_year_month = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_192,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_192,
                    LvalueRef::bind(temporary!(
                        __tmp_193 =
                            std_chrono_year_month_weekday::year(LvalueRef::bind(&raw const (*a)),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_194 =
                            std_chrono_year_month_weekday::month(LvalueRef::bind(&raw const (*a)),)
                    ))
                )
            );
            operator_add_61(LvalueRef::bind(&mut __tmp_192), LvalueRef::bind(n))
        }
    };
    return {
        temporary!(__tmp_195: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_196: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_197: std_chrono_weekday_indexed = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_195 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_196 = std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_197 = std_chrono_year_month_weekday::weekday_indexed(LvalueRef::bind(
                        &raw const (*a)
                    ),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_74(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_199: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_198: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_200: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_201: std_chrono_weekday_indexed = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_198 = {
                        temporary!(
                            __tmp_199 = std_chrono_year_month_weekday::year(LvalueRef::bind(
                                &raw const (*a)
                            ),)
                        );
                        operator_add_59(LvalueRef::bind(&mut __tmp_199), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_200 =
                        std_chrono_year_month_weekday::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_201 = std_chrono_year_month_weekday::weekday_indexed(LvalueRef::bind(
                        &raw const (*a)
                    ),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_75(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_203: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_202: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_weekday = a;
            temporary!(
                __tmp_202,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_202,
                    LvalueRef::bind(temporary!(
                        __tmp_203 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_73(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_202))
        }
    };
}
pub unsafe fn operator_sub_76(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_205: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_204: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_weekday = a;
            temporary!(
                __tmp_204,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_204,
                    LvalueRef::bind(temporary!(
                        __tmp_205 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_74(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_204))
        }
    };
}
impl std_chrono_year_month_weekday {
    pub unsafe fn operator_add_assign_5(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday = &(*this);
            operator_add_73(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_weekday {
    pub unsafe fn operator_sub_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday = &(*this);
            operator_sub_75(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_weekday {
    pub unsafe fn operator_add_assign_7(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday = &(*this);
            operator_add_74(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_weekday {
    pub unsafe fn operator_sub_assign_8(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday = &(*this);
            operator_sub_76(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_add_77(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: std_chrono_year_month = {
        temporary!(__tmp_207: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_208: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_206: std_chrono_year_month = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_206,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_206,
                    LvalueRef::bind(temporary!(
                        __tmp_207 = std_chrono_year_month_weekday_last::year(LvalueRef::bind(
                            &raw const (*a)
                        ),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_208 = std_chrono_year_month_weekday_last::month(LvalueRef::bind(
                            &raw const (*a)
                        ),)
                    ))
                )
            );
            operator_add_61(LvalueRef::bind(&mut __tmp_206), LvalueRef::bind(n))
        }
    };
    return {
        temporary!(__tmp_209: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_210: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_211: std_chrono_weekday_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday_last = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_209 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_210 = std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_211 = std_chrono_year_month_weekday_last::weekday_last(LvalueRef::bind(
                        &raw const (*a)
                    ),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_78(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_213: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_212: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_214: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_215: std_chrono_weekday_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday_last = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_212 = {
                        temporary!(
                            __tmp_213 = std_chrono_year_month_weekday_last::year(LvalueRef::bind(
                                &raw const (*a)
                            ),)
                        );
                        operator_add_59(LvalueRef::bind(&mut __tmp_213), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_214 = std_chrono_year_month_weekday_last::month(LvalueRef::bind(
                        &raw const (*a)
                    ),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_215 = std_chrono_year_month_weekday_last::weekday_last(LvalueRef::bind(
                        &raw const (*a)
                    ),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_79(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_217: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_216: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_weekday_last = a;
            temporary!(
                __tmp_216,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_216,
                    LvalueRef::bind(temporary!(
                        __tmp_217 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_77(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_216))
        }
    };
}
pub unsafe fn operator_sub_80(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_219: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_218: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_weekday_last = a;
            temporary!(
                __tmp_218,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_218,
                    LvalueRef::bind(temporary!(
                        __tmp_219 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_78(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_218))
        }
    };
}
impl std_chrono_year_month_weekday_last {
    pub unsafe fn operator_add_assign_2(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday_last = &(*this);
            operator_add_77(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_weekday_last {
    pub unsafe fn operator_sub_assign_3(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday_last = &(*this);
            operator_sub_79(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_weekday_last {
    pub unsafe fn operator_add_assign_4(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday_last = &(*this);
            operator_add_78(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_weekday_last {
    pub unsafe fn operator_sub_assign_5(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday_last = &(*this);
            operator_sub_80(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_div_81(
    a: LvalueRef<Const<std_chrono_year>>,
    b: LvalueRef<Const<std_chrono_month>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year;
    let b = b.as_ptr() as *const std_chrono_month;
    return {
        let mut __v: std_chrono_year_month = ZeroInitialization::zero_init();
        std_chrono_year_month::constructor_2(&raw mut __v, LvalueRef::bind(a), LvalueRef::bind(b));
        __v
    };
}
pub unsafe fn operator_div_82(
    a: LvalueRef<Const<std_chrono_year_month>>,
    mut b: i32,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month;
    return {
        temporary!(__tmp_220: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_221: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_222: std_chrono_day = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_220 = std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_221 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_222,
                    std_chrono_day::constructor_2(&raw mut __tmp_222, b as u32)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_div_83(
    a: LvalueRef<Const<std_chrono_year_month>>,
    b: LvalueRef<Const<std_chrono_weekday_indexed>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let b = b.as_ptr() as *const std_chrono_weekday_indexed;
    return {
        temporary!(__tmp_223: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_224: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_223 = std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_224 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(b),
            );
            __v
        }
    };
}
pub unsafe fn operator_div_84(
    a: LvalueRef<Const<std_chrono_year_month>>,
    b: LvalueRef<Const<std_chrono_weekday_last>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let b = b.as_ptr() as *const std_chrono_weekday_last;
    return {
        temporary!(__tmp_225: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_226: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday_last = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_225 = std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_226 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(b),
            );
            __v
        }
    };
}
pub static mut January_85: std::cell::LazyCell<std_chrono_month> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_chrono_month = ZeroInitialization::zero_init();
            std_chrono_month::constructor_2(&raw mut __v, 1_u32);
            __v
        }
    });
pub unsafe fn operator_eq_86(
    a: LvalueRef<Const<std_chrono_leap_second>>,
    b: LvalueRef<Const<std_chrono_leap_second>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_leap_second;
    let b = b.as_ptr() as *const std_chrono_leap_second;
    return {
        let _a: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = & ( * a ) . date_ ;
        let _b: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = & ( * b ) . date_ ;
        operator_eq_41(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
pub unsafe fn operator_cmp_87(
    a: LvalueRef<Const<std_chrono_leap_second>>,
    b: LvalueRef<Const<std_chrono_leap_second>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_leap_second;
    let b = b.as_ptr() as *const std_chrono_leap_second;
    return {
        let _a: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = & ( * a ) . date_ ;
        let _b: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = & ( * b ) . date_ ;
        operator_cmp_42(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
pub unsafe fn operator_cmp_88(
    a: LvalueRef<Const<std_chrono_leap_second>>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_leap_second;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    return {
        let _a: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = & ( * a ) . date_ ;
        operator_cmp_43(LvalueRef::bind(_a), LvalueRef::bind(b))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_leap_second {
    date_:
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    value_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_leap_second {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut date: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
        mut value: std_chrono_duration_long__std_ratio_1__1__,
    ) {
        (&raw mut (*this).date_).write(date);
        (&raw mut (*this).value_).write(value);
    }
    pub unsafe fn date(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        let this = this.as_ptr() as *const std_chrono_leap_second;
        return (*this).date_;
    }
    pub unsafe fn value(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1__ {
        let this = this.as_ptr() as *const std_chrono_leap_second;
        return (*this).value_;
    }
}
pub unsafe fn __cpp2rust_check_thread_89(mut error: i32) {
    if (error) != (0) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind((generic_category_53()).as_ptr() as *const std_error_category),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_adopt_lock_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_mutex {
    mutex_: ::libc::pthread_mutex_t,
}
impl std_mutex {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mutex_).write(std::mem::zeroed());
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        __cpp2rust_check_thread_89(libc::pthread_mutex_lock(
            &mut (*this).mutex_ as *mut ::libc::pthread_mutex_t,
        ));
    }
    pub unsafe fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std_mutex;
        return (libc::pthread_mutex_trylock(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t))
            == (0);
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        libc::pthread_mutex_unlock(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_mutex_t {
        let this = this.as_ptr() as *mut std_mutex;
        return &mut (*this).mutex_ as *mut ::libc::pthread_mutex_t;
    }
}
impl Destructible for std_mutex {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        libc::pthread_mutex_destroy(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_lock_guard_std_mutex_ {
    mutex_: *mut std_mutex,
}
impl std_lock_guard_std_mutex_ {
    pub unsafe fn constructor_1(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_ptr() as *mut std_mutex;
        (&raw mut (*this).mutex_).write(mutex);
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_lock_guard_std_mutex_;
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_chrono_sys_info {
    pub begin:
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    pub end:
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    pub offset: std_chrono_duration_long__std_ratio_1__1__,
    pub save: std_chrono_duration_long__std_ratio_60__1__,
    pub abbrev: Vec<libc::c_char>,
}
impl std_chrono_sys_info {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_chrono_sys_info>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_sys_info;
        (&raw mut (*this).begin).write((*_a0).begin);
        (&raw mut (*this).end).write((*_a0).end);
        (&raw mut (*this).offset).write((*_a0).offset);
        (&raw mut (*this).save).write((*_a0).save);
        (&raw mut (*this).abbrev).write(std::mem::replace(&mut (*_a0).abbrev, vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_1(&raw mut (*this).begin) ;
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_1(&raw mut (*this).end) ;
        (&raw mut (*this).offset).write(<std_chrono_duration_long__std_ratio_1__1__>::default());
        (&raw mut (*this).save).write(<std_chrono_duration_long__std_ratio_60__1__>::default());
        (&raw mut (*this).abbrev).write(vec![0]);
    }
}
pub static mut unique_90: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut nonexistent_91: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut ambiguous_92: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_chrono_local_info {
    pub result: i32,
    pub first: std_chrono_sys_info,
    pub second: std_chrono_sys_info,
}
impl std_chrono_local_info {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).result).write(0_i32);
        std_chrono_sys_info::constructor_1(&raw mut (*this).first);
        std_chrono_sys_info::constructor_1(&raw mut (*this).second);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_chrono_local_info>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_local_info;
        (&raw mut (*this).result).write((*_a0).result);
        std_chrono_sys_info::constructor_3(
            &raw mut (*this).first,
            RvalueRef::bind(&mut (*_a0).first),
        );
        std_chrono_sys_info::constructor_3(
            &raw mut (*this).second,
            RvalueRef::bind(&mut (*_a0).second),
        );
    }
}
pub type std_chrono_choose = i32;
pub const std_chrono_choose_earliest: std_chrono_choose = 0;
pub const std_chrono_choose_latest: std_chrono_choose = 1;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_chrono_nonexistent_local_time {
    pub __base: std_runtime_error,
}
impl std_chrono_nonexistent_local_time {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_chrono_nonexistent_local_time>(
            c"NSt6chrono22nonexistent_local_timeE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_chrono_nonexistent_local_time, __base.__base)
                as *mut std_chrono_nonexistent_local_time;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_chrono_nonexistent_local_time>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_chrono_nonexistent_local_time, __base.__base)
                as *mut std_chrono_nonexistent_local_time;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_chrono_nonexistent_local_time, __base.__base)
                as *mut std_chrono_nonexistent_local_time;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
}
impl std_chrono_nonexistent_local_time {
    unsafe fn delete_virtual(__p: *mut std_chrono_nonexistent_local_time) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_chrono_nonexistent_local_time {
    unsafe fn destroy_virtual(this: LvalueRef<std_chrono_nonexistent_local_time>) {
        let __p = this.as_ptr() as *mut std_chrono_nonexistent_local_time;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_chrono_nonexistent_local_time {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_chrono_nonexistent_local_time>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_chrono_nonexistent_local_time;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_chrono_nonexistent_local_time::__VTABLE_0));
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_chrono_nonexistent_local_time>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_nonexistent_local_time;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_chrono_nonexistent_local_time::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_chrono_ambiguous_local_time {
    pub __base: std_runtime_error,
}
impl std_chrono_ambiguous_local_time {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_chrono_ambiguous_local_time>(
            c"NSt6chrono20ambiguous_local_timeE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_chrono_ambiguous_local_time, __base.__base)
                as *mut std_chrono_ambiguous_local_time;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_chrono_ambiguous_local_time>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_chrono_ambiguous_local_time, __base.__base)
                as *mut std_chrono_ambiguous_local_time;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_chrono_ambiguous_local_time, __base.__base)
                as *mut std_chrono_ambiguous_local_time;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
}
impl std_chrono_ambiguous_local_time {
    unsafe fn delete_virtual(__p: *mut std_chrono_ambiguous_local_time) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_chrono_ambiguous_local_time {
    unsafe fn destroy_virtual(this: LvalueRef<std_chrono_ambiguous_local_time>) {
        let __p = this.as_ptr() as *mut std_chrono_ambiguous_local_time;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_chrono_ambiguous_local_time {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_chrono_ambiguous_local_time>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_chrono_ambiguous_local_time;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_chrono_ambiguous_local_time::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_chrono_ambiguous_local_time>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_ambiguous_local_time;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_chrono_ambiguous_local_time::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono___zone_rule_change {
    pub kind: libc::c_char,
    pub month: i32,
    pub week: i32,
    pub day: i32,
    pub time: i64,
}
impl std_chrono___zone_rule_change {
    pub unsafe fn seconds_in(this: LvalueRef<Const<Self>>, mut year: i32) -> i64 {
        let this = this.as_ptr() as *const std_chrono___zone_rule_change;
        let first : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_229: std_chrono_year = ZeroInitialization::zero_init());temporary!(__tmp_228: std_chrono_year_month = ZeroInitialization::zero_init());temporary!(__tmp_227: std_chrono_year_month_day = ZeroInitialization::zero_init());std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_227 =   { temporary!(__tmp_228 =   { temporary!(__tmp_229, std_chrono_year::constructor_2(&raw mut __tmp_229, year ) ); operator_div_81 ( LvalueRef ::bind ( & mut __tmp_229 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut January_85)) ) , ) }   ); operator_div_82 ( LvalueRef ::bind ( & mut __tmp_228 ) , 1 , ) }   ) ) ) ) , ) } ;
        if ((*this).kind as i32) == (('J' as libc::c_char) as i32) {
            let passed: bool = {
                temporary!(__tmp_230: std_chrono_year = ZeroInitialization::zero_init());
                (std_chrono_year::is_leap(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_230,
                        std_chrono_year::constructor_2(&raw mut __tmp_230, year)
                    ))),
                ))) && (((*this).day) >= (60))
            };
            return (((((*this).day) - (if passed { 0 } else { 1 })) as i64) * (86400_i64))
                + ((*this).time);
        }
        if ((*this).kind as i32) == (('n' as libc::c_char) as i32) {
            return (((*this).day as i64) * (86400_i64)) + ((*this).time);
        }
        let date: std_chrono_year_month = {
            temporary!(__tmp_231: std_chrono_year = ZeroInitialization::zero_init());
            temporary!(__tmp_232: std_chrono_month = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_231,
                    std_chrono_year::constructor_2(&raw mut __tmp_231, year)
                );
                temporary!(
                    __tmp_232,
                    std_chrono_month::constructor_2(&raw mut __tmp_232, (*this).month as u32)
                );
                operator_div_81(
                    LvalueRef::bind(&mut __tmp_231),
                    LvalueRef::bind(&mut __tmp_232),
                )
            }
        };
        object!(on, std_chrono_weekday::constructor_2((*this).day as u32));
        let found : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_234: std_chrono_weekday_last = ZeroInitialization::zero_init());temporary!(__tmp_233: std_chrono_year_month_weekday_last = ZeroInitialization::zero_init());temporary!(__tmp_236: std_chrono_weekday_indexed = ZeroInitialization::zero_init());temporary!(__tmp_235: std_chrono_year_month_weekday = ZeroInitialization::zero_init());if   ( ( * this ) . week ) == ( 5 )   { std_chrono_year_month_weekday_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(& ( * (temporary!(__tmp_233 =   { let _a: *const std_chrono_year_month  = & date ; temporary!(__tmp_234 = std_chrono_weekday :: operator_index_16 ( LvalueRef::bind(&raw const on ) ,  *std::cell::LazyCell::force_mut(&mut *&raw mut last_58)  , ) ); operator_div_84 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_234 ) , ) }   ) ) ) ) , ) } else { std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_235 =   { let _a: *const std_chrono_year_month  = & date ; temporary!(__tmp_236 = std_chrono_weekday :: operator_index_15 ( LvalueRef::bind(&raw const on ) ,   ( * this ) . week as u32   , ) ); operator_div_83 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_236 ) , ) }   ) ) ) ) , ) } } ;
        return {
            temporary!(__tmp_237: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            ((std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_237 = {
                        let _a: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & found ;
                        operator_sub_40(LvalueRef::bind(_a), LvalueRef::bind(&first))
                    }
                ))),
            ))) * (86400_i64))
                + ((*this).time)
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_chrono___zone_rule_change {
    fn default() -> Self {
        unsafe {
            std_chrono___zone_rule_change {
                kind: ('M' as libc::c_char),
                month: 0,
                week: 0,
                day: 0,
                time: 7200_i64,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_chrono___zone_rule {
    pub is_valid: bool,
    pub has_summer: bool,
    pub standard_name: Vec<libc::c_char>,
    pub summer_name: Vec<libc::c_char>,
    pub standard_offset: i64,
    pub summer_offset: i64,
    pub start: std_chrono___zone_rule_change,
    pub stop: std_chrono___zone_rule_change,
    text_: Vec<libc::c_char>,
    at_: usize,
}
impl std_chrono___zone_rule {
    pub unsafe fn constructor_1(this: *mut Self, text: LvalueRef<Const<Vec<libc::c_char>>>) {
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).is_valid).write(false);
        (&raw mut (*this).has_summer).write(false);
        (&raw mut (*this).standard_name).write(vec![0]);
        (&raw mut (*this).summer_name).write(vec![0]);
        (&raw mut (*this).standard_offset).write(0_i64);
        (&raw mut (*this).summer_offset).write(0_i64);
        (&raw mut (*this).start).write(<std_chrono___zone_rule_change>::default());
        (&raw mut (*this).stop).write(<std_chrono___zone_rule_change>::default());
        (&raw mut (*this).text_).write((*text).clone());
        (&raw mut (*this).at_).write(0_usize);
        if ((*this).text_).len() <= 1 {
            return;
        }
        {
            temporary!(__tmp_238: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (*this).standard_name = std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_238,
                        std_chrono___zone_rule::name(LvalueRef::bind(this), &raw mut __tmp_238,)
                    ))),
                    vec![0],
                );
            }
        };
        (*this).standard_offset = -std_chrono___zone_rule::time(LvalueRef::bind(this));
        (*this).is_valid = true;
        if ((*this).at_) == (((*this).text_).len() - 1) {
            return;
        }
        {
            temporary!(__tmp_239: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (*this).summer_name = std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_239,
                        std_chrono___zone_rule::name(LvalueRef::bind(this), &raw mut __tmp_239,)
                    ))),
                    vec![0],
                );
            }
        };
        (*this).summer_offset =
            if (std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32)
                == ((',' as libc::c_char) as i32)
            {
                ((*this).standard_offset) + (3600_i64)
            } else {
                -std_chrono___zone_rule::time(LvalueRef::bind(this))
            };
        (*this).has_summer =
            std_chrono___zone_rule::next(LvalueRef::bind(this), ',' as libc::c_char);
        if (*this).has_summer {
            (*this).start = std_chrono___zone_rule::read_change(LvalueRef::bind(this));
            std_chrono___zone_rule::next(LvalueRef::bind(this), ',' as libc::c_char);
            (*this).stop = std_chrono___zone_rule::read_change(LvalueRef::bind(this));
        }
    }
    pub unsafe fn info(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_chrono_sys_info,
        mut time: i64,
    ) {
        let this = this.as_ptr() as *const std_chrono___zone_rule;
        let info: *mut std_chrono_sys_info = __return as *mut std_chrono_sys_info;
        std_chrono_sys_info::constructor_1(__return);
        let _returned_info = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        {
            temporary!(__tmp_240: i32 = ZeroInitialization::zero_init());
            (*info).save = {
                let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(__tmp_240 = 0)),
                );
                __v
            }
        };
        if !((*this).has_summer) {
            ( * info ) . begin = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::min ( ) ;
            ( * info ) . end = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::max ( ) ;
            (*info).offset = {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(&(*this).standard_offset),
                );
                __v
            };
            {
                (*info).abbrev = ((*this).standard_name).clone();
            };
            _returned_info.release();
            return;
        }
        let year: i32 = {
            temporary!(__tmp_245: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_244: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_243: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_242: std_chrono_year_month_day = ZeroInitialization::zero_init());
            temporary!(__tmp_241: std_chrono_year = ZeroInitialization::zero_init());
            std_chrono_year::to_i32(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_241 = std_chrono_year_month_day::year(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_242,
                            std_chrono_year_month_day::constructor_3(
                                &raw mut __tmp_242,
                                LvalueRef::bind(temporary!(
                                    __tmp_243 = {
                                        temporary!(__tmp_244, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __tmp_244, LvalueRef::bind(temporary!(__tmp_245, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_245, LvalueRef::bind(& time )) ) )) );
                                        floor_35(LvalueRef::bind(&mut __tmp_244))
                                    }
                                ))
                            )
                        )))
                    ),)
                ))),
            ))
        };
        let mut before: i64 = (-9223372036854775807_i64) - (1_i64);
        let mut after: i64 = 9223372036854775807_i64;
        let mut is_summer: bool = false;
        {
            let mut y: i32 = (year) - (1);
            'loop_: while (y) <= ((year) + (1)) {
                'for_body: {
                    let first: i64 = {
                        temporary!(__tmp_250: std_chrono_year = ZeroInitialization::zero_init());
                        temporary!(__tmp_249: std_chrono_year_month = ZeroInitialization::zero_init());
                        temporary!(__tmp_248: std_chrono_year_month_day = ZeroInitialization::zero_init());
                        temporary!(__tmp_247: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
                        temporary!(__tmp_246: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
                        ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_246 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_247 = std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_248 =   { temporary!(__tmp_249 =   { temporary!(__tmp_250, std_chrono_year::constructor_2(&raw mut __tmp_250, y ) ); operator_div_81 ( LvalueRef ::bind ( & mut __tmp_250 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut January_85)) ) , ) }   ); operator_div_82 ( LvalueRef ::bind ( & mut __tmp_249 ) , 1 , ) }   ) ) ) ) , ) ) ) ) ) , ) ) ) ) ) , ) ) * ( 86400_i64 )
                    };
                    let starts: i64 = ((first)
                        + (std_chrono___zone_rule_change::seconds_in(
                            LvalueRef::bind(&raw const (*this).start),
                            y,
                        )))
                        - ((*this).standard_offset);
                    let stops: i64 = ((first)
                        + (std_chrono___zone_rule_change::seconds_in(
                            LvalueRef::bind(&raw const (*this).stop),
                            y,
                        )))
                        - ((*this).summer_offset);
                    let starts_later: bool = (starts) > (stops);
                    {
                        let mut i: i32 = 0;
                        'loop_: while (i) < (2) {
                            'for_body: {
                                let to_summer: bool =
                                    (((i) == (1)) as i32) == (starts_later as i32);
                                let at: i64 = if to_summer { starts } else { stops };
                                if (at) <= (time) {
                                    before = at;
                                    is_summer = to_summer;
                                } else if (at) < (after) {
                                    after = at;
                                }
                            }
                            i.prefix_inc();
                        }
                    }
                }
                y.prefix_inc();
            }
        }
        {
            temporary!(__tmp_251: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (*info).begin = {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_251, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_251, LvalueRef::bind(& before )) ) )) ;
                __v
            }
        };
        {
            temporary!(__tmp_252: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (*info).end = {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_252, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_252, LvalueRef::bind(& after )) ) )) ;
                __v
            }
        };
        (*info).offset = {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(if is_summer {
                    &(*this).summer_offset as *const i64
                } else {
                    &(*this).standard_offset as *const i64
                }),
            );
            __v
        };
        {
            (*info).abbrev = (*if is_summer {
                &(*this).summer_name as *const Vec<libc::c_char>
            } else {
                &(*this).standard_name as *const Vec<libc::c_char>
            })
            .clone();
        };
        if is_summer {
            {
                temporary!(__tmp_254: i64 = ZeroInitialization::zero_init());
                temporary!(__tmp_253: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
                (*info).save = {
                    temporary!(
                        __tmp_253,
                        std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                            &raw mut __tmp_253,
                            LvalueRef::bind(temporary!(
                                __tmp_254 = ((*this).summer_offset) - ((*this).standard_offset)
                            ))
                        )
                    );
                    duration_cast_25(LvalueRef::bind(&mut __tmp_253))
                }
            };
        }
        _returned_info.release();
        return;
    }
    unsafe fn peek(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_chrono___zone_rule;
        return if ((*this).at_) < (((*this).text_).len() - 1) {
            (&(*this)).text_[(*this).at_]
        } else {
            '\0' as libc::c_char
        };
    }
    unsafe fn next(this: LvalueRef<Self>, mut c: libc::c_char) -> bool {
        let this = this.as_ptr() as *mut std_chrono___zone_rule;
        if (std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32) != (c as i32)
        {
            return false;
        }
        (*this).at_.prefix_inc();
        return true;
    }
    unsafe fn name(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *mut std_chrono___zone_rule;
        let mut name: Vec<libc::c_char> = vec![0];
        let _dtor_name = DestroyGuard::new(&raw mut name);
        if std_chrono___zone_rule::next(LvalueRef::bind(this), '<' as libc::c_char) {
            'loop_: while (((*this).at_) < (((*this).text_).len() - 1))
                && (!(std_chrono___zone_rule::next(LvalueRef::bind(this), '>' as libc::c_char)))
            {
                {
                    let mut __tmp_255 = { (&mut (*this)).text_[(*this).at_.postfix_inc()] };
                    (name).append_chars(&[__tmp_255]);
                };
            }
            __return.write(std::mem::replace(&mut name, vec![0]));
            return;
        }
        'loop_: while (((std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const()))
            as i32)
            >= (('a' as libc::c_char) as i32))
            && ((std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32)
                <= (('z' as libc::c_char) as i32)))
            || (((std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32)
                >= (('A' as libc::c_char) as i32))
                && ((std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32)
                    <= (('Z' as libc::c_char) as i32)))
        {
            {
                let mut __tmp_256 = { (&mut (*this)).text_[(*this).at_.postfix_inc()] };
                (name).append_chars(&[__tmp_256]);
            };
        }
        __return.write(std::mem::replace(&mut name, vec![0]));
        return;
    }
    unsafe fn number(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_chrono___zone_rule;
        let mut n: i32 = 0;
        'loop_: while ((std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32)
            >= (('0' as libc::c_char) as i32))
            && ((std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32)
                <= (('9' as libc::c_char) as i32))
        {
            n = ((n) * (10))
                + (((&mut (*this)).text_[(*this).at_.postfix_inc()] as i32)
                    - (('0' as libc::c_char) as i32));
        }
        return n;
    }
    unsafe fn time(this: LvalueRef<Self>) -> i64 {
        let this = this.as_ptr() as *mut std_chrono___zone_rule;
        let negative: bool =
            std_chrono___zone_rule::next(LvalueRef::bind(this), '-' as libc::c_char);
        if !(negative) {
            std_chrono___zone_rule::next(LvalueRef::bind(this), '+' as libc::c_char);
        }
        let mut seconds: i64 =
            (std_chrono___zone_rule::number(LvalueRef::bind(this)) as i64) * (3600_i64);
        if std_chrono___zone_rule::next(LvalueRef::bind(this), ':' as libc::c_char) {
            seconds += ((std_chrono___zone_rule::number(LvalueRef::bind(this))) * (60)) as i64;
            if std_chrono___zone_rule::next(LvalueRef::bind(this), ':' as libc::c_char) {
                seconds += std_chrono___zone_rule::number(LvalueRef::bind(this)) as i64;
            }
        }
        return if negative { -seconds } else { seconds };
    }
    unsafe fn read_change(this: LvalueRef<Self>) -> std_chrono___zone_rule_change {
        let this = this.as_ptr() as *mut std_chrono___zone_rule;
        let mut c: std_chrono___zone_rule_change = <std_chrono___zone_rule_change>::default();
        if std_chrono___zone_rule::next(LvalueRef::bind(this), 'M' as libc::c_char) {
            c.month = std_chrono___zone_rule::number(LvalueRef::bind(this));
            std_chrono___zone_rule::next(LvalueRef::bind(this), '.' as libc::c_char);
            c.week = std_chrono___zone_rule::number(LvalueRef::bind(this));
            std_chrono___zone_rule::next(LvalueRef::bind(this), '.' as libc::c_char);
            c.day = std_chrono___zone_rule::number(LvalueRef::bind(this));
        } else {
            c.kind = if std_chrono___zone_rule::next(LvalueRef::bind(this), 'J' as libc::c_char) {
                'J' as libc::c_char
            } else {
                'n' as libc::c_char
            };
            c.day = std_chrono___zone_rule::number(LvalueRef::bind(this));
        }
        if std_chrono___zone_rule::next(LvalueRef::bind(this), '/' as libc::c_char) {
            c.time = std_chrono___zone_rule::time(LvalueRef::bind(this));
        }
        return c;
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_chrono___zone_rule>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono___zone_rule;
        (&raw mut (*this).is_valid).write((*_a0).is_valid);
        (&raw mut (*this).has_summer).write((*_a0).has_summer);
        (&raw mut (*this).standard_name)
            .write(std::mem::replace(&mut (*_a0).standard_name, vec![0]));
        (&raw mut (*this).summer_name).write(std::mem::replace(&mut (*_a0).summer_name, vec![0]));
        (&raw mut (*this).standard_offset).write((*_a0).standard_offset);
        (&raw mut (*this).summer_offset).write((*_a0).summer_offset);
        (&raw mut (*this).start).write((*_a0).start);
        (&raw mut (*this).stop).write((*_a0).stop);
        (&raw mut (*this).text_).write(std::mem::replace(&mut (*_a0).text_, vec![0]));
        (&raw mut (*this).at_).write((*_a0).at_);
    }
}
pub unsafe fn __zone_directory_93() -> *const libc::c_char {
    return c"/usr/share/zoneinfo/".as_ptr();
}
pub unsafe fn __read_file_94(
    __return: *mut Vec<libc::c_char>,
    name: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let name = name.as_ptr() as *const Vec<libc::c_char>;
    let mut text: Vec<libc::c_char> = vec![0];
    let _dtor_text = DestroyGuard::new(&raw mut text);
    let mut file: *mut ::libc::FILE = libc::fopen((*name).as_ptr(), c"rb".as_ptr());
    if !(!(file).is_null()) {
        __return.write(std::mem::replace(&mut text, vec![0]));
        return;
    }
    object!(chars, CxxVector<libc::c_char>, |chars| {
        Constructor::construct(chars, (4096_usize,))
    });
    'loop_: loop {
        let mut n: usize = c_fread(
            (chars).data() as *mut ::libc::c_void,
            1_usize,
            (chars).size(),
            file,
        );
        if !(n != 0) {
            break;
        }
        {
            let mut __tmp_257 = { ((chars).data()).cast_const() };
            (text).splice((text).len().saturating_sub(1)..(text).len(), {
                let mut v = ::std::slice::from_raw_parts(__tmp_257, n).to_vec();
                v.push(0);
                v
            });
        };
    }
    libc::fclose(file);
    __return.write(std::mem::replace(&mut text, vec![0]));
    return;
}
pub unsafe fn operator_eq_95(
    a: LvalueRef<Const<std_chrono_time_zone>>,
    b: LvalueRef<Const<std_chrono_time_zone>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_time_zone;
    let b = b.as_ptr() as *const std_chrono_time_zone;
    return (&(*a).name_) == (&(*b).name_);
}
pub unsafe fn operator_cmp_96(
    a: LvalueRef<Const<std_chrono_time_zone>>,
    b: LvalueRef<Const<std_chrono_time_zone>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_time_zone;
    let b = b.as_ptr() as *const std_chrono_time_zone;
    return StrongOrdering::from(((*a).name_).compare_chars(((*b).name_).chars()));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_chrono_time_zone_period {
    pub begin: i64,
    pub offset: i64,
    pub save: i64,
    pub name: Vec<libc::c_char>,
}
impl std_chrono_time_zone_period {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_chrono_time_zone_period>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_time_zone_period;
        (&raw mut (*this).begin).write((*_a0).begin);
        (&raw mut (*this).offset).write((*_a0).offset);
        (&raw mut (*this).save).write((*_a0).save);
        (&raw mut (*this).name).write(std::mem::replace(&mut (*_a0).name, vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).begin).write(0_i64);
        (&raw mut (*this).offset).write(0_i64);
        (&raw mut (*this).save).write(0_i64);
        (&raw mut (*this).name).write(vec![0]);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_chrono_time_zone {
    name_: Vec<libc::c_char>,
    is_loaded_: bool,
    periods_: CxxVector<std_chrono_time_zone_period>,
    rule_: Vec<libc::c_char>,
}
impl std_chrono_time_zone {
    pub unsafe fn constructor_1(this: *mut Self, name: ParameterObject<Vec<libc::c_char>>) {
        let name = name.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).name_).write(std::mem::replace(&mut (*name), vec![0]));
        (&raw mut (*this).is_loaded_).write(false);
        Constructor::construct(&raw mut (*this).periods_, ());
        (&raw mut (*this).rule_).write(vec![0]);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_chrono_time_zone>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_time_zone;
        (&raw mut (*this).name_).write(std::mem::replace(&mut (*_a0).name_, vec![0]));
        (&raw mut (*this).is_loaded_).write((*_a0).is_loaded_);
        Constructor::construct(
            &raw mut (*this).periods_,
            ((&mut (*_a0).periods_).bind_rvalue(),),
        );
        (&raw mut (*this).rule_).write(std::mem::replace(&mut (*_a0).rule_, vec![0]));
    }
    pub unsafe fn name(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_chrono_time_zone;
        return basic_string_convert_97(LvalueRef::bind(&(*this).name_));
    }
    unsafe fn __number(
        data: LvalueRef<Const<Vec<libc::c_char>>>,
        mut at: usize,
        mut size: usize,
    ) -> i64 {
        let data = data.as_ptr() as *const Vec<libc::c_char>;
        let negative: bool = ((((&(*data))[at] as u8) as i32) & (128)) != (0);
        let mut n: u64 = if negative { !0_u64 } else { 0_u64 };
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (size) {
                'for_body: {
                    n = ((n) << (8)) | (((&(*data))[(at).wrapping_add(i)] as u8) as u64);
                }
                i.prefix_inc();
            }
        }
        return n as i64;
    }
    unsafe fn __load(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_chrono_time_zone;
        std::cell::LazyCell::force(&*&raw const loading_98);
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut loading_98))
            ))
        );
        if (*this).is_loaded_ {
            return;
        }
        (*(&raw const (*this).is_loaded_).cast_mut()) = true;
        object!(data, Vec<libc::c_char>, |data| {
            temporary!(__tmp_258: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_258 = {
                        let mut __tmp_259 = { __zone_directory_93() };
                        let mut __s =
                            ::std::slice::from_raw_parts(__tmp_259, libc::strlen(__tmp_259))
                                .to_vec();
                        __s.extend_from_slice(&(*this).name_);
                        __s
                    }
                );
                __read_file_94(data, LvalueRef::bind(&mut __tmp_258))
            }
        });
        if {
            temporary!(__tmp_260: Vec<libc::c_char> = ZeroInitialization::zero_init());
            (((data).len() - 1) < (44_usize))
                || (!((*temporary!(
                    __tmp_260 = {
                        let __range = (0_usize)
                            ..::std::cmp::min((0_usize).saturating_add(4_usize), (data).len() - 1);
                        let mut __tmp1 = (data)[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                )) == {
                    std::slice::from_raw_parts(
                        c"TZif".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"TZif".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                }))
        } {
            {
                temporary!(__tmp_261: std_chrono_time_zone_period = ZeroInitialization::zero_init());
                CxxVector::push_back(
                    ((&raw const (*this).periods_).cast_mut()).bind_lvalue(),
                    (temporary!(
                        __tmp_261 = std_chrono_time_zone_period {
                            begin: ((-9223372036854775807_i64) - (1_i64)),
                            offset: 0_i64,
                            save: 0_i64,
                            name: std::slice::from_raw_parts(
                                c"UTC".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"UTC".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec(),
                        }
                    ))
                    .bind_rvalue(),
                )
            };
            return;
        }
        let mut header: usize = 0_usize;
        let mut width: usize = 4_usize;
        if (data[4_usize] as i32) >= (('2' as libc::c_char) as i32) {
            header = std_chrono_time_zone::__end(LvalueRef::bind(&data), 0_usize, 4_usize);
            width = 8_usize;
        }
        let times: usize = std_chrono_time_zone::__number(
            LvalueRef::bind(&data),
            (header).wrapping_add(32_usize),
            4_usize,
        ) as usize;
        let types: usize = std_chrono_time_zone::__number(
            LvalueRef::bind(&data),
            (header).wrapping_add(36_usize),
            4_usize,
        ) as usize;
        let at: usize = (header).wrapping_add(44_usize);
        let indexes: usize = (at).wrapping_add((times).wrapping_mul(width));
        let records: usize = (indexes).wrapping_add(times);
        let names: usize = (records).wrapping_add((types).wrapping_mul(6_usize));
        let mut standard: i64 = 0_i64;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) <= (times) {
                'for_body: {
                    let type_: usize = if (i) == (0_usize) {
                        0
                    } else {
                        (data[((indexes).wrapping_add(i)).wrapping_sub(1_usize)] as u8) as i32
                    } as usize;
                    let record: usize = (records).wrapping_add((type_).wrapping_mul(6_usize));
                    object!(p, std_chrono_time_zone_period::constructor_1());
                    p.begin = if (i) == (0_usize) {
                        (-9223372036854775807_i64) - (1_i64)
                    } else {
                        {
                            let _at: usize =
                                (at).wrapping_add(((i).wrapping_sub(1_usize)).wrapping_mul(width));
                            let _size: usize = width;
                            std_chrono_time_zone::__number(LvalueRef::bind(&data), _at, _size)
                        }
                    };
                    p.offset =
                        std_chrono_time_zone::__number(LvalueRef::bind(&data), record, 4_usize);
                    let is_summer: bool = (data[(record).wrapping_add(4_usize)] as i32) != (0);
                    if !(is_summer) {
                        standard = p.offset;
                    }
                    if is_summer {
                        p.save = (p.offset) - (standard);
                        {
                            let mut next: usize = i;
                            'loop_: while ((p.save) != (3600_i64)) && ((next) < (times)) {
                                'for_body: {
                                    let other: usize = (records).wrapping_add(
                                        ((data[(indexes).wrapping_add(next)] as u8) as usize)
                                            .wrapping_mul(6_usize as usize),
                                    );
                                    if (data[(other).wrapping_add(4_usize)] as i32) == (0) {
                                        let save: i64 = (p.offset)
                                            - (std_chrono_time_zone::__number(
                                                LvalueRef::bind(&data),
                                                other,
                                                4_usize,
                                            ));
                                        p.save = if ((save) == (3600_i64)) || ((p.save) <= (0_i64))
                                        {
                                            save
                                        } else {
                                            p.save
                                        };
                                        break 'loop_;
                                    }
                                }
                                next.prefix_inc();
                            }
                        }
                        p.save = if (p.save) <= (0_i64) {
                            3600_i64
                        } else {
                            p.save
                        };
                    } else {
                        p.save = 0_i64;
                    }
                    {
                        temporary!(__tmp_262: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            p.name = std::mem::replace(
                                &mut (*(temporary!(
                                    __tmp_262 = {
                                        let mut __tmp_263 = {
                                            (data).as_ptr().offset((names) as isize).offset(
                                                ((data[(record).wrapping_add(5_usize)] as u8)
                                                    as i32)
                                                    as isize,
                                            )
                                        };
                                        std::slice::from_raw_parts(
                                            __tmp_263,
                                            (0..).take_while(|&i| *(__tmp_263).add(i) != 0).count()
                                                + 1,
                                        )
                                        .to_vec()
                                    }
                                ))),
                                vec![0],
                            );
                        }
                    };
                    if ((i) > (0_usize))
                        && (((*((*this).periods_).back()).offset) == (p.offset))
                        && (((*((*this).periods_).back()).save) == (p.save))
                        && ((&(*((*this).periods_).back()).name) == (&p.name))
                    {
                        break 'for_body;
                    }
                    if ((i) > (0_usize)) && ((p.begin) <= (-((1_i64) << (59)))) {
                        assign!((*((*this).periods_).back()) = p);
                        (*((*this).periods_).back()).begin = (-9223372036854775807_i64) - (1_i64);
                        break 'for_body;
                    }
                    CxxVector::push_back(
                        ((&raw const (*this).periods_).cast_mut()).bind_lvalue(),
                        (&mut p).bind_lvalue_const(),
                    );
                }
                i.prefix_inc();
            }
        }
        if (width) == (8_usize) {
            let rule: usize =
                (std_chrono_time_zone::__end(LvalueRef::bind(&data), header, 8_usize))
                    .wrapping_add(1_usize);
            let end: usize = (data).find_chars(&['\n' as libc::c_char], rule);
            if ((rule) < ((data).len() - 1)) && ((end) != (usize::MAX)) {
                {
                    temporary!(__tmp_264: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        (*(&raw const (*this).rule_).cast_mut()) = std::mem::replace(
                            &mut (*(temporary!(
                                __tmp_264 = {
                                    let __range = (rule)
                                        ..::std::cmp::min(
                                            (rule).saturating_add((end).wrapping_sub(rule)),
                                            (data).len() - 1,
                                        );
                                    let mut __tmp1 = (data)[__range].to_vec();
                                    __tmp1.push(0);
                                    __tmp1
                                }
                            ))),
                            vec![0],
                        );
                    }
                };
            }
        }
    }
    unsafe fn __end(
        data: LvalueRef<Const<Vec<libc::c_char>>>,
        mut header: usize,
        mut width: usize,
    ) -> usize {
        let data = data.as_ptr() as *const Vec<libc::c_char>;
        let count: FnPtr<fn(usize) -> usize> = lambda!(
            {
                let data: *const Vec<libc::c_char> = data;
                let header: *mut usize = &mut header;
            },
            |mut i: usize| -> usize {
                return std_chrono_time_zone::__number(
                    LvalueRef::bind(data),
                    ((*header).wrapping_add(20_usize)).wrapping_add((i).wrapping_mul(4_usize)),
                    4_usize,
                ) as usize;
            }
        );
        return ((((((((header).wrapping_add(44_usize))
            .wrapping_add((count.call(3_usize)).wrapping_mul(width)))
        .wrapping_add(count.call(3_usize)))
        .wrapping_add((count.call(4_usize)).wrapping_mul(6_usize)))
        .wrapping_add(count.call(5_usize)))
        .wrapping_add((count.call(2_usize)).wrapping_mul((width).wrapping_add(4_usize))))
        .wrapping_add(count.call(1_usize)))
        .wrapping_add(count.call(0_usize));
    }
    unsafe fn __info(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_chrono_sys_info,
        mut time: i64,
    ) {
        let this = this.as_ptr() as *const std_chrono_time_zone;
        std_chrono_time_zone::__load(LvalueRef::bind(this));
        let mut i: usize = (((*this).periods_).size()).wrapping_sub(1_usize);
        'loop_: while ((i) > (0_usize)) && (((*((*this).periods_).element(i)).begin) > (time)) {
            i.prefix_dec();
        }
        let found: *const std_chrono_time_zone_period = &(*((*this).periods_).element(i));
        if (((i).wrapping_add(1_usize)) == (((*this).periods_).size()))
            && (!(((*this).rule_).len() <= 1))
        {
            object!(
                rule,
                std_chrono___zone_rule::constructor_1(LvalueRef::bind(
                    &(*(&raw const (*this).rule_).cast_mut())
                ))
            );
            if rule.has_summer {
                let info: *mut std_chrono_sys_info = __return as *mut std_chrono_sys_info;
                std_chrono___zone_rule::info(LvalueRef::bind(&raw const rule), __return, time);
                let _returned_info = ::libcc2rs::ReturnGuard::new({
                    let __object = __return;
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
                    }
                });
                if {
                    temporary!(__tmp_265: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
                    ( std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_265 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * info ) . begin ) , ) ) ) ) ) , ) ) < ( ( * found ) . begin )
                } {
                    {
                        temporary!(__tmp_266: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
                        (*info).begin = {
                            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_266, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_266, LvalueRef::bind(& ( * found ) . begin )) ) )) ;
                            __v
                        }
                    };
                }
                _returned_info.release();
                return;
            }
        }
        let info: *mut std_chrono_sys_info = __return as *mut std_chrono_sys_info;
        std_chrono_sys_info::constructor_1(__return);
        let _returned_info = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        {
            temporary!(__tmp_267: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (*info).begin = if ((*found).begin) == ((-9223372036854775807_i64) - (1_i64)) {
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::min ( )
            } else {
                {
                    let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_267, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_267, LvalueRef::bind(& ( * found ) . begin )) ) )) ;
                    __v
                }
            }
        };
        {
            temporary!(__tmp_268: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (*info).end = if ((i).wrapping_add(1_usize)) == (((*this).periods_).size()) {
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::max ( )
            } else {
                {
                    let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_268, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_268, LvalueRef::bind(& (*(( * this ) . periods_ ).element( ( i ) . wrapping_add ( 1_usize )  )) . begin )) ) )) ;
                    __v
                }
            }
        };
        (*info).offset = {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(&(*found).offset),
            );
            __v
        };
        {
            temporary!(__tmp_269: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (*info).save = {
                temporary!(
                    __tmp_269,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                        &raw mut __tmp_269,
                        LvalueRef::bind(&(*found).save)
                    )
                );
                duration_cast_25(LvalueRef::bind(&mut __tmp_269))
            }
        };
        {
            (*info).abbrev = ((*found).name).clone();
        };
        _returned_info.release();
        return;
    }
}
pub unsafe fn operator_eq_99(
    a: LvalueRef<Const<std_chrono_time_zone_link>>,
    b: LvalueRef<Const<std_chrono_time_zone_link>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_time_zone_link;
    let b = b.as_ptr() as *const std_chrono_time_zone_link;
    return (&(*a).name_) == (&(*b).name_);
}
pub unsafe fn operator_cmp_100(
    a: LvalueRef<Const<std_chrono_time_zone_link>>,
    b: LvalueRef<Const<std_chrono_time_zone_link>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_time_zone_link;
    let b = b.as_ptr() as *const std_chrono_time_zone_link;
    return StrongOrdering::from(((*a).name_).compare_chars(((*b).name_).chars()));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_chrono_time_zone_link {
    name_: Vec<libc::c_char>,
    target_: Vec<libc::c_char>,
}
impl std_chrono_time_zone_link {
    pub unsafe fn constructor_1(
        this: *mut Self,
        name: ParameterObject<Vec<libc::c_char>>,
        target: ParameterObject<Vec<libc::c_char>>,
    ) {
        let name = name.as_ptr() as *mut Vec<libc::c_char>;
        let target = target.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).name_).write(std::mem::replace(&mut (*name), vec![0]));
        (&raw mut (*this).target_).write(std::mem::replace(&mut (*target), vec![0]));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_chrono_time_zone_link>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_time_zone_link;
        (&raw mut (*this).name_).write(std::mem::replace(&mut (*_a0).name_, vec![0]));
        (&raw mut (*this).target_).write(std::mem::replace(&mut (*_a0).target_, vec![0]));
    }
    pub unsafe fn name(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_chrono_time_zone_link;
        return basic_string_convert_97(LvalueRef::bind(&(*this).name_));
    }
    pub unsafe fn target(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_chrono_time_zone_link;
        return basic_string_convert_97(LvalueRef::bind(&(*this).target_));
    }
}
static mut loading_98: std::cell::LazyCell<std_mutex> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: std_mutex = {
            let mut __v: std_mutex = ZeroInitialization::zero_init();
            std_mutex::constructor_1(&raw mut __v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut loading_98),
            ))
        });
        __static
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: u32 = 17_u32;
    object!(d, std_chrono_day::constructor_2(n));
    assert!((std_chrono_day::to_u32(LvalueRef::bind(&raw const d),)) == (17_u32));
    return 0;
}
pub unsafe fn allocator_operator_EqualEqual_101(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_period>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_period>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_chrono_time_zone_period>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_chrono_time_zone_period>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_102(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_time_zone>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_time_zone>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_chrono_time_zone>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_chrono_time_zone>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_103(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_link>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_link>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_chrono_time_zone_link>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_chrono_time_zone_link>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_104(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_leap_second>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_leap_second>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_chrono_leap_second>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_chrono_leap_second>;
    return true;
}
pub unsafe fn basic_string_convert_97(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            &raw mut __v,
            (*self_).as_ptr(),
            (*self_).len() - 1,
        );
        __v
    };
}
pub unsafe fn char_traits_eq_48(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_47(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    {
        return (((*a) as u8) as i32) < (((*b) as u8) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_chrono_time_zone
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(libcc2rs::is_lt({
            let _a: *const Self = a;
            operator_cmp_96(LvalueRef::bind(_a), LvalueRef::bind(b))
        }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_chrono_time_zone_link
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(libcc2rs::is_lt({
            let _a: *const Self = a;
            operator_cmp_100(LvalueRef::bind(_a), LvalueRef::bind(b))
        }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_chrono_leap_second {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_chrono_time_zone_period {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_chrono_time_zone_period::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_chrono_time_zone_period {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_chrono_leap_second {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_chrono_time_zone {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_chrono_time_zone::constructor_2(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_chrono_time_zone_link {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_chrono_time_zone_link::constructor_2(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const num_0);
    std::cell::LazyCell::force(&*&raw const den_2);
    std::cell::LazyCell::force(&*&raw const num_4);
    std::cell::LazyCell::force(&*&raw const den_5);
    std::cell::LazyCell::force(&*&raw const num_6);
    std::cell::LazyCell::force(&*&raw const den_7);
    std::cell::LazyCell::force(&*&raw const num_8);
    std::cell::LazyCell::force(&*&raw const den_9);
    std::cell::LazyCell::force(&*&raw const num_10);
    std::cell::LazyCell::force(&*&raw const den_11);
    std::cell::LazyCell::force(&*&raw const num_12);
    std::cell::LazyCell::force(&*&raw const den_13);
    std::cell::LazyCell::force(&*&raw const num_15);
    std::cell::LazyCell::force(&*&raw const den_16);
    std::cell::LazyCell::force(&*&raw const is_steady_45);
    std::cell::LazyCell::force(&*&raw const npos_46);
    std::cell::LazyCell::force(&*&raw const last_58);
    std::cell::LazyCell::force(&*&raw const January_85);
    std::cell::LazyCell::force(&*&raw const unique_90);
    std::cell::LazyCell::force(&*&raw const nonexistent_91);
    std::cell::LazyCell::force(&*&raw const ambiguous_92);
}
