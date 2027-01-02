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
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_5: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1000 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__1000_ {
    __empty: EmptyObject,
}
pub static mut num_7: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_8: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1000__1_ {
    __empty: EmptyObject,
}
pub static mut num_9: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1000000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_10: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1000000__1_ {
    __empty: EmptyObject,
}
pub static mut num_11: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1000000000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_12: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1000000000__1_ {
    __empty: EmptyObject,
}
pub static mut num_13: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((60_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_14: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_60__1_ {
    __empty: EmptyObject,
}
pub static mut num_15: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_16: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (3600000000000 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__3600000000000_ {
    __empty: EmptyObject,
}
pub static mut __is_ratio_v_18: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_19: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_20: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_21: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_22: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_23: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_24: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_26: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_27: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_28: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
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
        (&raw mut (*this).count_).write({ temporary!(__tmp_0: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = duration_cast_29 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
impl std_chrono_duration_long__std_ratio_1__1000000__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1000000__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000__;
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_2: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_2 = duration_cast_30 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1000__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
        return (*this).count_;
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1000__ {
        return {
            temporary!(__tmp_3: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_3 = std_chrono_duration_values_long_::zero()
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_4: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_4 = duration_cast_31 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
impl std_chrono_duration_double__std_ratio_1__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<f64>>) {
        let count = count.as_ptr() as *const f64;
        (&raw mut (*this).count_).write((*count) as f64);
    }
}
impl std_chrono_duration_double__std_ratio_1__1__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_5: std_chrono_duration_double__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_double__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = duration_cast_32 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_double__std_ratio_1__1__ {
    count_: f64,
}
impl std_chrono_duration_double__std_ratio_1__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_chrono_duration_double__std_ratio_1__1__;
        return (*this).count_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d =  d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__  ; (&raw mut (*this).since_epoch_).write(  * d   ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ; return ( * this ) . since_epoch_ ;
} }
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
}
pub unsafe fn duration_cast_33(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_6: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_6 = if (1000000000 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_29(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_7: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_7 = if (1 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_30(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_8: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_8 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1000 as i64) as i64)
                    } else {
                        if (1000 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1000 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_34(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_9: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_9 = if (1000 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1000 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((1000 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_32(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_double__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_10: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_double__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_double__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_10 = if (1000 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as f64)
                            * ((1 as i64) as f64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as f64)
                                / ((1000 as i64) as f64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as f64)
                                * ((1 as i64) as f64))
                                / ((1000 as i64) as f64)
                        }
                    } as f64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_35(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_11: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_11 = if (1000 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1000 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((1000 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_36(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_3600__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_12: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_3600__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_12 = if (3600000000000 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((3600000000000 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((3600000000000 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_31(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_13: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_13 = if (1 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_37(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_14: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_14 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1000000 as i64) as i64)
                    } else {
                        if (1000000 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1000000 as i64) as i64))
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
impl std_chrono_duration_long__std_ratio_1__1000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_3600__1__ {}
impl std_chrono_duration_double__std_ratio_1__1__ {}
impl std_chrono_duration_double__std_ratio_1__1__ {}
pub unsafe fn operator_add_38(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_16: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_17: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_15: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_15 =
                        (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_16,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                                    &raw mut __tmp_16,
                                    LvalueRef::bind(a)
                                )
                            )))
                        ),)) + (std_chrono_duration_long__std_ratio_1__1000__::count(
                            LvalueRef::bind(&(*(temporary!(__tmp_17 = *b)))),
                        ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_39(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_19: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_20: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_18: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_18 = (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_19 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_20 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_div_40(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> i64 {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    return {
        temporary!(__tmp_21: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_22: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
            &(*(temporary!(
                __tmp_21,
                std_chrono_duration_long__std_ratio_60__1__::constructor_4_2(
                    &raw mut __tmp_21,
                    LvalueRef::bind(a)
                )
            ))),
        ))) / (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_22 = *b))),
        )))
    };
}
pub unsafe fn operator_lt_41(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_23: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_24: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
            &(*(temporary!(
                __tmp_23,
                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                    &raw mut __tmp_23,
                    LvalueRef::bind(a)
                )
            ))),
        ))) < (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_24 = *b))),
        )))
    };
}
pub unsafe fn operator_lt_42(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_25: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_26: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_25 = *a))),
        ))) < (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_26 = *b))),
        )))
    };
}
pub unsafe fn operator_gt_43(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        let _a: *const std_chrono_duration_long__std_ratio_1__1__ = b;
        operator_lt_41(LvalueRef::bind(_a), LvalueRef::bind(a))
    };
}
pub unsafe fn operator_le_44(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return !({
        let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = b;
        operator_lt_42(LvalueRef::bind(_a), LvalueRef::bind(a))
    });
}
pub unsafe fn operator_sub_45(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    return {
        temporary!(__tmp_27: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_28: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_27 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_28 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_sub_39(
                LvalueRef::bind(&mut __tmp_27),
                LvalueRef::bind(&mut __tmp_28),
            )
        }
    };
}
pub unsafe fn __read_clock_46(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let mut time: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime(id, &mut time as *mut ::libc::timespec);
    return {
        temporary!(__tmp_29: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_29 = ((time.tv_sec as i64) * (1000000000_i64)) + (time.tv_nsec)
                )),
            );
            __v
        }
    };
}
pub static mut is_steady_47: std::cell::LazyCell<bool> =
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
            temporary!(__tmp_30: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_30 = __read_clock_46 ( libc::CLOCK_REALTIME , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        return {
            temporary!(__tmp_32: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_31: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_31 = {
                        temporary!(__tmp_32 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) );
                        duration_cast_33(LvalueRef::bind(&mut __tmp_32))
                    }
                ))),
            )) as ::libc::time_t
        };
    }    pub unsafe fn from_time_t ( mut t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_34: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_33: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_33, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_33, LvalueRef::bind(temporary!(__tmp_34, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_34, LvalueRef::bind(& *(&raw const t ).cast::<i64>() )) ) )) ) )) ;
                __v
            }
        };
    }
}
pub static mut is_steady_48: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_steady_clock {
    __empty: EmptyObject,
}
impl std_chrono_steady_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_35: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_35 = __read_clock_46 ( libc::CLOCK_MONOTONIC , ) ) )) ;
                __v
            }
        };
    }
}
pub unsafe fn operator_literal_h_49(mut n: u64) -> std_chrono_duration_long__std_ratio_3600__1__ {
    return {
        temporary!(__tmp_36: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_3600__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_36 = n as i64)),
            );
            __v
        }
    };
}
pub unsafe fn operator_literal_min_50(mut n: u64) -> std_chrono_duration_long__std_ratio_60__1__ {
    return {
        temporary!(__tmp_37: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_37 = n as i64)),
            );
            __v
        }
    };
}
pub unsafe fn operator_literal_s_51(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1__ {
    return {
        temporary!(__tmp_38: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_38 = n as i64)),
            );
            __v
        }
    };
}
pub unsafe fn operator_literal_ms_52(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1000__ {
    return {
        temporary!(__tmp_39: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_39 = n as i64)),
            );
            __v
        }
    };
}
pub static mut in_place_index_53: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn sleep_for_54(time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>) {
    let time = time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    if {
        temporary!(__tmp_40: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = time;
            temporary!(__tmp_40 = std_chrono_duration_long__std_ratio_1__1000__::zero());
            operator_le_44(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_40))
        }
    } {
        return;
    }
    let ns: std_chrono_duration_long__std_ratio_1__1000000000__ =
        duration_cast_37(LvalueRef::bind(time));
    let mut left: ::libc::timespec = std::mem::zeroed();
    left.tv_sec = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
        &raw const ns,
    ))) / (1000000000_i64)) as ::libc::time_t;
    left.tv_nsec = (std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
        &raw const ns,
    ))) % (1000000000_i64);
    'loop_: while (libc::nanosleep(
        (&raw mut left as *mut ::libc::timespec).cast_const(),
        &mut left as *mut ::libc::timespec,
    )) != (0)
    {}
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t0 : std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = std_chrono_steady_clock::now ( ) ;
    let mut ms: std_chrono_duration_long__std_ratio_1__1000__ = {
        temporary!(__tmp_41: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_42: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_41 = operator_literal_s_51(2_u64,));
            temporary!(__tmp_42 = operator_literal_ms_52(5_u64,));
            operator_add_38(
                LvalueRef::bind(&mut __tmp_41),
                LvalueRef::bind(&mut __tmp_42),
            )
        }
    };
    libc::printf(
        c"%ld\n".as_ptr() as *const libc::c_char,
        std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(&raw const ms)) as i64,
    );
    let mut s: std_chrono_duration_long__std_ratio_1__1__ = duration_cast_34(LvalueRef::bind(&ms));
    libc::printf(
        c"%ld %d\n".as_ptr() as *const libc::c_char,
        std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(&raw const s)) as i64,
        ({
            let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = &ms;
            operator_gt_43(LvalueRef::bind(_a), LvalueRef::bind(&s))
        }) as i32,
    );
    object!(
        f,
        std_chrono_duration_double__std_ratio_1__1__::constructor_4_2(LvalueRef::bind(&ms))
    );
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        std_chrono_duration_double__std_ratio_1__1__::count(LvalueRef::bind(&raw const f)),
    );
    {
        temporary!(__tmp_43: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_43 = operator_literal_ms_52(1_u64,));
            sleep_for_54(LvalueRef::bind(&mut __tmp_43))
        }
    };
    let mut dt: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_44: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_44 = std_chrono_steady_clock::now());
            operator_sub_45(LvalueRef::bind(&mut __tmp_44), LvalueRef::bind(&t0))
        }
    };
    {
        temporary!(__tmp_45: std_chrono_duration_long__std_ratio_1__1000000__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ((std_chrono_duration_long__std_ratio_1__1000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_45 = duration_cast_35(LvalueRef::bind(&dt),)))),
            ))) >= (1000_i64)) as i32,
        )
    };
    let mut now: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_46: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_46 = std_chrono_system_clock::now ( ) ) ) ) ) , )
    };
    {
        temporary!(__tmp_47: std_chrono_duration_long__std_ratio_3600__1__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_47 = duration_cast_36(LvalueRef::bind(&now),)))),
            ))) > (400000_i64)) as i32,
        )
    };
    {
        temporary!(__tmp_48: std_chrono_duration_long__std_ratio_3600__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_49: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%ld\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_48 = operator_literal_h_49(1_u64,));
                temporary!(__tmp_49 = operator_literal_min_50(1_u64,));
                operator_div_40(
                    LvalueRef::bind(&mut __tmp_48),
                    LvalueRef::bind(&mut __tmp_49),
                )
            }) as i64,
        )
    };
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const num_0);
    std::cell::LazyCell::force(&*&raw const den_2);
    std::cell::LazyCell::force(&*&raw const num_4);
    std::cell::LazyCell::force(&*&raw const den_5);
    std::cell::LazyCell::force(&*&raw const num_7);
    std::cell::LazyCell::force(&*&raw const den_8);
    std::cell::LazyCell::force(&*&raw const num_9);
    std::cell::LazyCell::force(&*&raw const den_10);
    std::cell::LazyCell::force(&*&raw const num_11);
    std::cell::LazyCell::force(&*&raw const den_12);
    std::cell::LazyCell::force(&*&raw const num_13);
    std::cell::LazyCell::force(&*&raw const den_14);
    std::cell::LazyCell::force(&*&raw const num_15);
    std::cell::LazyCell::force(&*&raw const den_16);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_18);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_19);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_20);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_21);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_22);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_23);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_24);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_25);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_26);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_27);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_28);
    std::cell::LazyCell::force(&*&raw const is_steady_47);
    std::cell::LazyCell::force(&*&raw const is_steady_48);
    std::cell::LazyCell::force(&*&raw const in_place_index_53);
}
