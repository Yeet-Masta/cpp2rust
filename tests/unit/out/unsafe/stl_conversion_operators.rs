#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut __is_ratio_v_0: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_1: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_2: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_3: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_4: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_6: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_7: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_10: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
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
            temporary!(__tmp_0: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_0 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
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
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
pub static mut in_place_index_13: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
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
            temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_1: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_1,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_1,
                        LvalueRef::bind(temporary!(__tmp_2 = 1))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_1),
                )
            })
            .as_ptr() as *mut std_chrono_day))
        });
    }
    pub unsafe fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_ptr() as *mut std_chrono_day;
        return LvalueRef::bind({
            temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_3: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_3,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_3,
                        LvalueRef::bind(temporary!(__tmp_4 = 1))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_3),
                )
            })
            .as_ptr() as *mut std_chrono_day))
        });
    }
    pub unsafe fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_ptr() as *mut std_chrono_day;
        let mut old: std_chrono_day = *this;
        {
            temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_5: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_5,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_5,
                        LvalueRef::bind(temporary!(__tmp_6 = 1))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_5),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_ptr() as *mut std_chrono_day;
        let mut old: std_chrono_day = *this;
        {
            temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_7: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_7,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_7,
                        LvalueRef::bind(temporary!(__tmp_8 = 1))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_7),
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
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_0);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_1);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_2);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_3);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_4);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_5);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_6);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_7);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_8);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_9);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_10);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_11);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_12);
    std::cell::LazyCell::force(&*&raw const in_place_index_13);
}
