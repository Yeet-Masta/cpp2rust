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
    std::cell::LazyCell::new(|| unsafe { ((1000000000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_10: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1000000000__1_ {
    __empty: EmptyObject,
}
pub static mut num_11: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_12: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__1_ {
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
    std::cell::LazyCell::new(|| unsafe { ((3600_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_16: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_3600__1_ {
    __empty: EmptyObject,
}
pub static mut num_17: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((86400_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_18: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_86400__1_ {
    __empty: EmptyObject,
}
pub static mut num_19: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_20: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (86400 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__86400_ {
    __empty: EmptyObject,
}
pub static mut num_22: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_23: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (60 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__60_ {
    __empty: EmptyObject,
}
pub static mut num_25: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_26: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1440 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__1440_ {
    __empty: EmptyObject,
}
pub static mut num_28: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_29: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (3600 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__3600_ {
    __empty: EmptyObject,
}
pub static mut num_31: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_32: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (86400000 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__86400000_ {
    __empty: EmptyObject,
}
pub static mut num_34: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((60000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_35: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_60000__1_ {
    __empty: EmptyObject,
}
pub static mut num_36: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((86400000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_37: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_86400000__1_ {
    __empty: EmptyObject,
}
pub static mut num_38: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_39: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (3600000 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__3600000_ {
    __empty: EmptyObject,
}
pub static mut num_41: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((3600000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_42: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_3600000__1_ {
    __empty: EmptyObject,
}
pub static mut num_43: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_44: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (60000 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__60000_ {
    __empty: EmptyObject,
}
pub static mut __is_ratio_v_46: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_47: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_48: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_49: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_50: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_52: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_53: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_54: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_55: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_56: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_57: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_58: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_59: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_60: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut ratio_less_v_61: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut ratio_less_v_63: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut ratio_less_v_64: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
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
        (&raw mut (*this).count_).write({ temporary!(__tmp_0: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = duration_cast_66 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_2: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_2 = duration_cast_67 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_3: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_3 = duration_cast_68 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_4: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_4 = duration_cast_69 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn constructor_4_5(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_5: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = duration_cast_70 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
        return (*this).count_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1000__;
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1000__;
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
        (*this).count_ -= (*other).count_;
        return LvalueRef::bind(&mut (*this));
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
        (&raw mut (*this).count_).write({ temporary!(__tmp_7: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_7 = duration_cast_71 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_8: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_8 = duration_cast_72 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_5(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_9: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_9 = duration_cast_73 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1__;
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1__;
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        (*this).count_ -= (*other).count_;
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
        (&raw mut (*this).count_).write({ temporary!(__tmp_13: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_13 = duration_cast_74 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_86400__1__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_86400__1__;
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (*this).count_ -= (*other).count_;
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
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) -> LvalueRef<
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    > {
        let this =  this.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        std_chrono_duration_long__std_ratio_1__1__::operator_sub_assign(
            LvalueRef::bind(&raw mut (*this).since_epoch_),
            LvalueRef::bind(d),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn min()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_15: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_15 = std_chrono_duration_long__std_ratio_1__1__::min ( ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn max()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_16: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_16 = std_chrono_duration_long__std_ratio_1__1__::max ( ) ) )) ;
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
    }    pub unsafe fn operator_sub_assign ( this: LvalueRef<Self> , d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__ >>, ) -> LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >{
        let this =  this.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        std_chrono_duration_long__std_ratio_86400__1__::operator_sub_assign(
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
pub struct std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ {
    since_epoch_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ {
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
        let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___  ;
        return (*this).since_epoch_;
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
        let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
        return (*this).since_epoch_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).since_epoch_)
            .write(std_chrono_duration_long__std_ratio_1__1000__::zero());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) {
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
        (&raw mut (*this).since_epoch_).write(*d);
    }
    pub unsafe fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1000__ {
        let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___  ;
        return (*this).since_epoch_;
    }    pub unsafe fn operator_sub_assign ( this: LvalueRef<Self> , d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__ >>, ) -> LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >{
        let this =  this.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___  ;
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
        std_chrono_duration_long__std_ratio_1__1000__::operator_sub_assign(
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
pub struct std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000__,
}
impl std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).since_epoch_)
            .write(std_chrono_duration_long__std_ratio_1__1000__::zero());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) {
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
        (&raw mut (*this).since_epoch_).write(*d);
    }
    pub unsafe fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1000__ {
        let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___  ;
        return (*this).since_epoch_;
    }
}
pub static mut treat_as_floating_point_v_75: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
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
pub unsafe fn duration_cast_76(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_17: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_17 = if (1000000000 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_66(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_18: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_18 = if (1 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_74(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_19: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_19 = if (1 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_71(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    return {
        temporary!(__tmp_20: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_20 = if (1 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_72(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_21: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_21 = if (1 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_77(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_22: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_22 = if (86400 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_78(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_23: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_23 = if (60 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_79(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_3600__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_24: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_3600__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_24 = if (3600 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((3600 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((3600 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_73(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_25: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_25 = if (1 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_80(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_26: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_26 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_70(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    return {
        temporary!(__tmp_27: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_27 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60000 as i64) as i64)
                    } else {
                        if (60000 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((60000 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_67(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_28: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_28 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((86400000 as i64) as i64)
                    } else {
                        if (86400000 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((86400000 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_81(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_29: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_29 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_68(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_30: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_30 = if (1 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_82(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_31: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_31 = if (86400000 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((86400000 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((86400000 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_83(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_3600__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_32: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_3600__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_32 = if (3600000 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((3600000 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((3600000 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_69(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_33: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_33 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((3600000 as i64) as i64)
                    } else {
                        if (3600000 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((3600000 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_84(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_34: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_34 = if (60000 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((60000 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((60000 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_85(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_35: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_35 = if (1000 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_86(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    return {
        temporary!(__tmp_36: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_36 = if (1440 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1440 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((1440 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_87(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_37: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_37 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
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
impl std_chrono_duration_long__std_ratio_1__1000__ {}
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
pub unsafe fn operator_add_88(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_39: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_40: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_38: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_38 = (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_39 = *a)))),
                    )) + (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_40 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_89(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_42: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_43: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_41: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_41 = (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_42 = *a)))),
                    )) + (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_43 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_90(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_45: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_46: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_44: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_44 =
                        (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_45,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                                    &raw mut __tmp_45,
                                    LvalueRef::bind(a)
                                )
                            )))
                        ),)) + (std_chrono_duration_long__std_ratio_1__1000__::count(
                            LvalueRef::bind(&(*(temporary!(__tmp_46 = *b)))),
                        ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_91(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_48: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_49: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_47: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_47 = (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_48 = *a)))),
                    )) + (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_49 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_92(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_51: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_52: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_50: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_50 =
                        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_51,
                                std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                                    &raw mut __tmp_51,
                                    LvalueRef::bind(a)
                                )
                            )))
                        ),)) + (std_chrono_duration_long__std_ratio_1__1__::count(
                            LvalueRef::bind(&(*(temporary!(__tmp_52 = *b)))),
                        ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_93(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_54: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_55: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_53: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_53 = (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_54 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_55 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_94(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_57: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_58: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_56: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_56 = (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_57 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_58 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_95(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_60: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_61: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_59: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_59 = (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_60 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_61,
                                std_chrono_duration_long__std_ratio_1__1__::constructor_4_5(
                                    &raw mut __tmp_61,
                                    LvalueRef::bind(b)
                                )
                            )))
                        ),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_96(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    return {
        temporary!(__tmp_63: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_64: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_62: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_62 = (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_63 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_64,
                                std_chrono_duration_long__std_ratio_1__1__::constructor_4_3(
                                    &raw mut __tmp_64,
                                    LvalueRef::bind(b)
                                )
                            )))
                        ),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_97(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_66: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_67: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_65: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_65 = (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_66 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_67,
                                std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                                    &raw mut __tmp_67,
                                    LvalueRef::bind(b)
                                )
                            )))
                        ),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_98(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_69: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_70: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_68: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_68 = (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_69 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_70,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                                    &raw mut __tmp_70,
                                    LvalueRef::bind(b)
                                )
                            )))
                        ),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_99(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_72: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_73: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_71: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_71 = (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_72 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_73,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_4(
                                    &raw mut __tmp_73,
                                    LvalueRef::bind(b)
                                )
                            )))
                        ),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_100(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    return {
        temporary!(__tmp_75: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_76: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_74: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_74 = (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_75 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_76,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_5(
                                    &raw mut __tmp_76,
                                    LvalueRef::bind(b)
                                )
                            )))
                        ),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_101(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_78: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_79: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_77: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_77 = (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_78 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000__::count(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_79,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_3(
                                    &raw mut __tmp_79,
                                    LvalueRef::bind(b)
                                )
                            )))
                        ),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_eq_102(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    return {
        temporary!(__tmp_80: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_81: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_80 = *a))),
        ))) == (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_81 = *b))),
        )))
    };
}
pub unsafe fn operator_cmp_103(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_82: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_83: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_82 = *a))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_83 = *b))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_104(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_84: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_85: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_84,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                        &raw mut __tmp_84,
                        LvalueRef::bind(a)
                    )
                ))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_85 = *b))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_105(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_86: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_87: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_86,
                    std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                        &raw mut __tmp_86,
                        LvalueRef::bind(a)
                    )
                ))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_87 = *b))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_106(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_88: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_89: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_88 = *a))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_89 = *b))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_107(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_90: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_91: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_90 = *a))),
            ))),
            &(std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_91 = *b))),
            ))),
        ))
    };
}
pub unsafe fn floor_108(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let mut t: std_chrono_duration_long__std_ratio_86400__1__ =
        duration_cast_77(LvalueRef::bind(d));
    if libcc2rs::is_gt({
        let _a: *const std_chrono_duration_long__std_ratio_86400__1__ = &t;
        operator_cmp_104(LvalueRef::bind(_a), LvalueRef::bind(d))
    }) {
        return {
            temporary!(__tmp_92: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_92 = (std_chrono_duration_long__std_ratio_86400__1__::count(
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
pub unsafe fn floor_109(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let mut t: std_chrono_duration_long__std_ratio_86400__1__ =
        duration_cast_82(LvalueRef::bind(d));
    if libcc2rs::is_gt({
        let _a: *const std_chrono_duration_long__std_ratio_86400__1__ = &t;
        operator_cmp_105(LvalueRef::bind(_a), LvalueRef::bind(d))
    }) {
        return {
            temporary!(__tmp_93: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_93 = (std_chrono_duration_long__std_ratio_86400__1__::count(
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
pub unsafe fn floor_110(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let mut t: std_chrono_duration_long__std_ratio_86400__1__ =
        duration_cast_87(LvalueRef::bind(d));
    if libcc2rs::is_gt({
        let _a: *const std_chrono_duration_long__std_ratio_86400__1__ = &t;
        operator_cmp_107(LvalueRef::bind(_a), LvalueRef::bind(d))
    }) {
        return {
            temporary!(__tmp_94: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_94 = (std_chrono_duration_long__std_ratio_86400__1__::count(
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
pub unsafe fn abs_111(
    mut d: std_chrono_duration_long__std_ratio_1__1__,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    return {
        temporary!(__tmp_96: i64 = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_95: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            libcc2rs::is_gteq({
                let _a: *const std_chrono_duration_long__std_ratio_1__1__ = &d;
                temporary!(__tmp_95 = std_chrono_duration_long__std_ratio_1__1__::zero());
                operator_cmp_103(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_95))
            })
        } {
            d
        } else {
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_96 = -std_chrono_duration_long__std_ratio_1__1__::count(
                            LvalueRef::bind(&raw const d),
                        )
                    )),
                );
                __v
            }
        }
    };
}
pub unsafe fn abs_112(
    mut d: std_chrono_duration_long__std_ratio_1__1000__,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    return {
        temporary!(__tmp_98: i64 = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_97: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
            libcc2rs::is_gteq({
                let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = &d;
                temporary!(__tmp_97 = std_chrono_duration_long__std_ratio_1__1000__::zero());
                operator_cmp_106(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_97))
            })
        } {
            d
        } else {
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_98 = -std_chrono_duration_long__std_ratio_1__1000__::count(
                            LvalueRef::bind(&raw const d),
                        )
                    )),
                );
                __v
            }
        }
    };
}
pub unsafe fn time_point_cast_113(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___ >>,
) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___ {
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___  ;
    return {
        temporary!(__tmp_100: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_99: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_99 =   { temporary!(__tmp_100 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); duration_cast_81 ( LvalueRef ::bind ( & mut __tmp_100 ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn time_point_cast_114(
    t: LvalueRef<
        Const<
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
        >,
    >,
) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ {
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___  ;
    return {
        temporary!(__tmp_102: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_101: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_101 =   { temporary!(__tmp_102 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); duration_cast_80 ( LvalueRef ::bind ( & mut __tmp_102 ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn time_point_cast_115(
    t: LvalueRef<
        Const<
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
        >,
    >,
) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ {
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___  ;
    return {
        temporary!(__tmp_104: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_103: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_103 =   { temporary!(__tmp_104 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); duration_cast_77 ( LvalueRef ::bind ( & mut __tmp_104 ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_add_116(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_106: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_105: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_105 =   { temporary!(__tmp_106 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_88 ( LvalueRef ::bind ( & mut __tmp_106 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_add_117(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___ {
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_108: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_107: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_107 =   { temporary!(__tmp_108 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_90 ( LvalueRef ::bind ( & mut __tmp_108 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_add_118(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ {
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_110: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_109: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_109 =   { temporary!(__tmp_110 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_92 ( LvalueRef ::bind ( & mut __tmp_110 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_119(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_112: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_111: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_111 =   { temporary!(__tmp_112 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_sub_93 ( LvalueRef ::bind ( & mut __tmp_112 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_120(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    return {
        temporary!(__tmp_113: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_114: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_113 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_114 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_sub_93(
                LvalueRef::bind(&mut __tmp_113),
                LvalueRef::bind(&mut __tmp_114),
            )
        }
    };
}
pub unsafe fn __read_clock_121(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let mut time: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime(id, &mut time as *mut ::libc::timespec);
    return {
        temporary!(__tmp_115: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_115 = ((time.tv_sec as i64) * (1000000000_i64)) + (time.tv_nsec)
                )),
            );
            __v
        }
    };
}
pub static mut is_steady_122: std::cell::LazyCell<bool> =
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
            temporary!(__tmp_116: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_116 = __read_clock_121 ( libc::CLOCK_REALTIME , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        return {
            temporary!(__tmp_118: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_117: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_117 = {
                        temporary!(__tmp_118 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) );
                        duration_cast_76(LvalueRef::bind(&mut __tmp_118))
                    }
                ))),
            )) as ::libc::time_t
        };
    }    pub unsafe fn from_time_t ( mut t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_120: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_119: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_119, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_119, LvalueRef::bind(temporary!(__tmp_120, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_120, LvalueRef::bind(& *(&raw const t ).cast::<i64>() )) ) )) ) )) ;
                __v
            }
        };
    }
}
pub unsafe fn operator_literal_min_123(mut n: u64) -> std_chrono_duration_long__std_ratio_60__1__ {
    return {
        temporary!(__tmp_121: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_121 = n as i64)),
            );
            __v
        }
    };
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    container_: *mut Vec<libc::c_char>,
}
impl std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<Vec<libc::c_char>>) {
        let container = container.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).container_).write(container);
    }    pub unsafe fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<libc::c_char >>, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *const libc::c_char;
        {
            let mut __tmp_122 = { (*this).container_ };
            let mut __tmp_123 = { *value };
            (*__tmp_122).pop();
            (*__tmp_122).push(__tmp_123);
            (*__tmp_122).push(0)
        };
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return *this;
    }
}
impl IteratorTraits
    for std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn back_inserter_124(
    container: LvalueRef<Vec<libc::c_char>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let container = container.as_ptr() as *mut Vec<libc::c_char>;
    return {
        let mut __v: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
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
pub static mut in_place_index_125: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub type std_errc = i32;
pub const std_errc_address_family_not_supported: std_errc = 97;
pub const std_errc_address_in_use: std_errc = 98;
pub const std_errc_address_not_available: std_errc = 99;
pub const std_errc_already_connected: std_errc = 106;
pub const std_errc_argument_list_too_long: std_errc = 7;
pub const std_errc_argument_out_of_domain: std_errc = 33;
pub const std_errc_bad_address: std_errc = 14;
pub const std_errc_bad_file_descriptor: std_errc = 9;
pub const std_errc_bad_message: std_errc = 74;
pub const std_errc_broken_pipe: std_errc = 32;
pub const std_errc_connection_aborted: std_errc = 103;
pub const std_errc_connection_already_in_progress: std_errc = 114;
pub const std_errc_connection_refused: std_errc = 111;
pub const std_errc_connection_reset: std_errc = 104;
pub const std_errc_cross_device_link: std_errc = 18;
pub const std_errc_destination_address_required: std_errc = 89;
pub const std_errc_device_or_resource_busy: std_errc = 16;
pub const std_errc_directory_not_empty: std_errc = 39;
pub const std_errc_executable_format_error: std_errc = 8;
pub const std_errc_file_exists: std_errc = 17;
pub const std_errc_file_too_large: std_errc = 27;
pub const std_errc_filename_too_long: std_errc = 36;
pub const std_errc_function_not_supported: std_errc = 38;
pub const std_errc_host_unreachable: std_errc = 113;
pub const std_errc_identifier_removed: std_errc = 43;
pub const std_errc_illegal_byte_sequence: std_errc = 84;
pub const std_errc_inappropriate_io_control_operation: std_errc = 25;
pub const std_errc_interrupted: std_errc = 4;
pub const std_errc_invalid_argument: std_errc = 22;
pub const std_errc_invalid_seek: std_errc = 29;
pub const std_errc_io_error: std_errc = 5;
pub const std_errc_is_a_directory: std_errc = 21;
pub const std_errc_message_size: std_errc = 90;
pub const std_errc_network_down: std_errc = 100;
pub const std_errc_network_reset: std_errc = 102;
pub const std_errc_network_unreachable: std_errc = 101;
pub const std_errc_no_buffer_space: std_errc = 105;
pub const std_errc_no_child_process: std_errc = 10;
pub const std_errc_no_link: std_errc = 67;
pub const std_errc_no_lock_available: std_errc = 37;
pub const std_errc_no_message_available: std_errc = 61;
pub const std_errc_no_message: std_errc = 42;
pub const std_errc_no_protocol_option: std_errc = 92;
pub const std_errc_no_space_on_device: std_errc = 28;
pub const std_errc_no_stream_resources: std_errc = 63;
pub const std_errc_no_such_device_or_address: std_errc = 6;
pub const std_errc_no_such_device: std_errc = 19;
pub const std_errc_no_such_file_or_directory: std_errc = 2;
pub const std_errc_no_such_process: std_errc = 3;
pub const std_errc_not_a_directory: std_errc = 20;
pub const std_errc_not_a_socket: std_errc = 88;
pub const std_errc_not_a_stream: std_errc = 60;
pub const std_errc_not_connected: std_errc = 107;
pub const std_errc_not_enough_memory: std_errc = 12;
pub const std_errc_not_supported: std_errc = 95;
pub const std_errc_operation_canceled: std_errc = 125;
pub const std_errc_operation_in_progress: std_errc = 115;
pub const std_errc_operation_not_permitted: std_errc = 1;
pub const std_errc_operation_not_supported: std_errc = 95;
pub const std_errc_operation_would_block: std_errc = 11;
pub const std_errc_owner_dead: std_errc = 130;
pub const std_errc_permission_denied: std_errc = 13;
pub const std_errc_protocol_error: std_errc = 71;
pub const std_errc_protocol_not_supported: std_errc = 93;
pub const std_errc_read_only_file_system: std_errc = 30;
pub const std_errc_resource_deadlock_would_occur: std_errc = 35;
pub const std_errc_resource_unavailable_try_again: std_errc = 11;
pub const std_errc_result_out_of_range: std_errc = 34;
pub const std_errc_state_not_recoverable: std_errc = 131;
pub const std_errc_stream_timeout: std_errc = 62;
pub const std_errc_text_file_busy: std_errc = 26;
pub const std_errc_timed_out: std_errc = 110;
pub const std_errc_too_many_files_open_in_system: std_errc = 23;
pub const std_errc_too_many_files_open: std_errc = 24;
pub const std_errc_too_many_links: std_errc = 31;
pub const std_errc_too_many_symbolic_link_levels: std_errc = 40;
pub const std_errc_value_too_large: std_errc = 75;
pub const std_errc_wrong_protocol_type: std_errc = 91;
pub unsafe fn operator_eq_126(
    _a0: LvalueRef<Const<std_to_chars_result>>,
    _a1: LvalueRef<Const<std_to_chars_result>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const std_to_chars_result;
    let _a1 = _a1.as_ptr() as *const std_to_chars_result;
    return (((*_a0).ptr) == ((*_a1).ptr)) && (((*_a0).ec) == ((*_a1).ec));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_to_chars_result {
    pub ptr: *mut libc::c_char,
    pub ec: std_errc,
}
pub type std_chars_format = i32;
pub const std_chars_format_scientific: std_chars_format = 1;
pub const std_chars_format_fixed: std_chars_format = 2;
pub const std_chars_format_hex: std_chars_format = 4;
pub const std_chars_format_general: std_chars_format = 3;
pub unsafe fn to_chars_127(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: i32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [libc::c_char; 33] = [0 as libc::c_char; 33];
    let mut size: i32 = 0;
    let mut negative: bool = (value) < (0);
    let mut __do_while = true;
    'loop_: while __do_while || ((value) != (0)) {
        __do_while = false;
        let mut digit: i32 = (value) % (base);
        if (digit) < (0) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if (digit) < (10) {
            (('0' as libc::c_char) as i32) + (digit)
        } else {
            ((('a' as libc::c_char) as i32) + (digit)) - (10)
        } as libc::c_char;
        value = ((value) / (base)) as i32;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as libc::c_char;
    }
    if (((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (size as i64)
    {
        return std_to_chars_result {
            ptr: last,
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while (size) > (0) {
        (*first.postfix_inc()) = digits[(*size.prefix_dec()) as usize];
    }
    return std_to_chars_result {
        ptr: first,
        ec: 0_i32,
    };
}
pub unsafe fn __charconv_parse_128(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f32,
) -> f32 {
    return libc::strtof(s, end);
}
pub unsafe fn __charconv_parse_129(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod(s, end);
}
pub unsafe fn __charconv_parse_130(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod(s, end);
}
pub unsafe fn __charconv_print_131(
    mut s: *mut libc::c_char,
    mut n: usize,
    mut format: libc::c_char,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: [libc::c_char; 5] = [
        '%' as libc::c_char,
        '.' as libc::c_char,
        '*' as libc::c_char,
        format,
        '\0' as libc::c_char,
    ];
    return libc::snprintf(
        s as *mut libc::c_char,
        n as usize,
        spec.as_ptr() as *const libc::c_char,
        precision,
        value,
    );
}
pub unsafe fn __charconv_print_132(
    mut s: *mut libc::c_char,
    mut n: usize,
    mut format: libc::c_char,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: [libc::c_char; 6] = [
        '%' as libc::c_char,
        '.' as libc::c_char,
        '*' as libc::c_char,
        'L' as libc::c_char,
        format,
        '\0' as libc::c_char,
    ];
    return libcc2rs::unsafe_va::vsnprintf(
        s as *mut libc::c_char,
        n as usize,
        spec.as_ptr() as *const libc::c_char,
        [(precision).into(), (value).into()].as_ptr(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___charconv_decimal {
    pub digits: [libc::c_char; 40],
    pub size: i32,
    pub exponent: i32,
}
pub unsafe fn __charconv_next_133(mut text: *mut libc::c_char) -> bool {
    let mut p: *mut libc::c_char = text;
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        p.prefix_inc();
    }
    'loop_: while (p) != (text) {
        p.prefix_dec();
        if ((*p) as i32) == (('.' as libc::c_char) as i32) {
            continue 'loop_;
        }
        if ((*p) as i32) != (('9' as libc::c_char) as i32) {
            (*p).prefix_inc();
            return true;
        }
        (*p) = '0' as libc::c_char;
    }
    return false;
}
pub unsafe fn __charconv_shortest_134(mut value: f32) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexpf(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64 as f32);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_131(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_128(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f32,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_133(text.as_mut_ptr()))
                    && ((__charconv_parse_128(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f32,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub unsafe fn __charconv_shortest_135(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexp(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_131(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_129(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_133(text.as_mut_ptr()))
                    && ((__charconv_parse_129(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub unsafe fn __charconv_shortest_136(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexp(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_132(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_130(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_133(text.as_mut_ptr()))
                    && ((__charconv_parse_130(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___charconv_output {
    pub first: *mut libc::c_char,
    pub last: *mut libc::c_char,
    pub failed: bool,
}
impl std___charconv_output {
    pub unsafe fn put_1(this: LvalueRef<Self>, mut c: libc::c_char) {
        let this = this.as_ptr() as *mut std___charconv_output;
        if ((*this).first) == ((*this).last) {
            (*this).failed = true;
        } else {
            (*(*this).first.postfix_inc()) = c;
        }
    }
    pub unsafe fn put_2(this: LvalueRef<Self>, mut s: *const libc::c_char) {
        let this = this.as_ptr() as *mut std___charconv_output;
        'loop_: while ((*s) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                std___charconv_output::put_1(LvalueRef::bind(this), *s);
            }
            s.prefix_inc();
        }
    }
    pub unsafe fn result(this: LvalueRef<Const<Self>>) -> std_to_chars_result {
        let this = this.as_ptr() as *const std___charconv_output;
        return std_to_chars_result {
            ptr: if (*this).failed {
                (*this).last
            } else {
                (*this).first
            },
            ec: if (*this).failed {
                std_errc_value_too_large
            } else {
                0_i32
            },
        };
    }
}
pub unsafe fn __charconv_put_special_137(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f32>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f32;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_special_138(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f64;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_special_139(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f64;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_exponent_140(
    out: LvalueRef<std___charconv_output>,
    mut letter: libc::c_char,
    mut exponent: i32,
    mut min_digits: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), letter);
    std___charconv_output::put_1(
        LvalueRef::bind(&raw mut (*out)),
        if (exponent) < (0) {
            '-' as libc::c_char
        } else {
            '+' as libc::c_char
        },
    );
    let mut digits: [libc::c_char; 8] = [0 as libc::c_char; 8];
    let mut end: *mut libc::c_char = ({
        let _first: *mut libc::c_char = digits.as_mut_ptr();
        let _last: *mut libc::c_char = digits
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 8]>()) as isize);
        to_chars_127(
            _first,
            _last,
            if (exponent) < (0) {
                -exponent
            } else {
                exponent
            },
            10,
        )
    })
    .ptr;
    if (((end as usize)
        .wrapping_sub(digits.as_mut_ptr() as usize)
        .cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (min_digits as i64)
    {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '0' as libc::c_char);
    }
    {
        let mut p: *const libc::c_char = (digits.as_mut_ptr()).cast_const();
        'loop_: while (p) != ((end).cast_const()) {
            'for_body: {
                std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
            }
            p.prefix_inc();
        }
    }
}
pub unsafe fn __charconv_put_hex_141(
    out: LvalueRef<std___charconv_output>,
    mut value: f32,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f32)) && ((value) < (f32::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbnf(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if false {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libc::snprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            value as f64,
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_131(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    if (true) && ((precision) >= (0)) && ((value) != (0_f32)) && ((value) < (f32::MIN_POSITIVE)) {
        let mut bits: u32 = (libcc2rs::math::scalbnf(value, (126) + (24))) as u32;
        if (precision) < (6) {
            let mut unit: u32 = (1_u32) << ((4) * ((6) - (precision)));
            let mut rest: u32 = (bits).wrapping_rem(unit);
            bits = (bits).wrapping_sub(rest);
            if ((rest) > ((unit).wrapping_div(2_u32)))
                || (((rest) == ((unit).wrapping_div(2_u32)))
                    && ((((bits).wrapping_div(unit)).wrapping_rem(2_u32)) == (1_u32)))
            {
                bits = (bits).wrapping_add(unit);
            }
        }
        std___charconv_output::put_1(
            LvalueRef::bind(&raw mut (*out)),
            ((('0' as libc::c_char) as u32).wrapping_add((bits) >> (24))) as libc::c_char,
        );
        if (precision) > (0) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '.' as libc::c_char);
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (precision) {
                'for_body: {
                    bits = ((bits) & (16777215_u32)) << (4);
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut (*out)),
                        *c"0123456789abcdef"
                            .as_ptr()
                            .offset(((bits) >> (24)) as isize),
                    );
                }
                i.prefix_inc();
            }
        }
        __charconv_put_exponent_140(LvalueRef::bind(out), 'p' as libc::c_char, -126_i32, 1);
        return;
    }
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_140(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_put_hex_142(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f64)) && ((value) < (f64::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if false {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libc::snprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            value as f64,
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_131(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    {}
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_140(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_put_hex_143(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f64)) && ((value) < (f64::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if true {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libcc2rs::unsafe_va::vsnprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            [(value as f64).into()].as_ptr(),
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_132(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    {}
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_140(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_to_chars_144(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_137(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_141(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_134(value);
    let mut exponent: i32 = if (value) == (0_f32) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_140(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_131(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_131(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
        {
            let __p = text;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_145(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_138(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_142(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_135(value);
    let mut exponent: i32 = if (value) == (0_f64) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_140(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_131(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_131(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
        {
            let __p = text;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_146(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_139(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_143(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_136(value);
    let mut exponent: i32 = if (value) == (0_f64) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_140(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_132(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_132(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
        {
            let __p = text;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_147(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_137(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_141(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_131(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_131(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_148(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_138(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_142(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_131(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_131(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_149(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_139(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_143(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_132(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_132(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn to_chars_150(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
) -> std_to_chars_result {
    return __charconv_to_chars_144(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_151(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_144(first, last, value, format, false);
}
pub unsafe fn to_chars_152(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_147(first, last, value, format, precision);
}
pub unsafe fn to_chars_153(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
) -> std_to_chars_result {
    return __charconv_to_chars_145(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_154(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_145(first, last, value, format, false);
}
pub unsafe fn to_chars_155(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_148(first, last, value, format, precision);
}
pub unsafe fn to_chars_156(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
) -> std_to_chars_result {
    return __charconv_to_chars_146(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_157(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_146(first, last, value, format, false);
}
pub unsafe fn to_chars_158(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_149(first, last, value, format, precision);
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
pub static mut npos_159: std::cell::LazyCell<usize> =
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
                        char_traits_lt_160(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_160(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
                if char_traits_eq_161(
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
            temporary!(__tmp_124: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_124 = 0 as libc::c_char);
                char_traits_eq_161(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_124),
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
pub unsafe fn operator_eq_162(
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
pub unsafe fn operator_eq_163(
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
pub unsafe fn operator_cmp_164(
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_monostate {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_format_error {
    pub __base: std_runtime_error,
}
impl std_format_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_format_error>(c"St12format_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_format_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error;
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
impl std_format_error {
    unsafe fn delete_virtual(__p: *mut std_format_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_format_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_format_error>) {
        let __p = this.as_ptr() as *mut std_format_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_format_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_runtime_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_runtime_error::constructor_2(&raw mut (*this).__base, what);
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_format_error>>) {
        let _a0 = _a0.as_ptr() as *const std_format_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_format_error>) {
        let _a0 = _a0.as_ptr() as *mut std_format_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
}
pub unsafe fn __throw_format_error_166(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_format_error = Box::leak(Box::new(<std_format_error>::zero_init()));
            std_format_error::constructor_2(__p, what);
            __p
        },
        "format_error",
        [
            ("St12format_error", |__p| Box::new(__p)),
            ("St13runtime_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_parse_context_char_ {
    _M_begin: *const libc::c_char,
    _M_end: *const libc::c_char,
    _M_next: usize,
    _M_indexing: i32,
}
impl std_basic_format_parse_context_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut format: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: usize,
    ) {
        (&raw mut (*this)._M_begin).write(
            std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                &raw const format,
            )),
        );
        (&raw mut (*this)._M_end).write(std_basic_string_view_char__std_char_traits_char__::end(
            LvalueRef::bind(&raw const format),
        ));
        (&raw mut (*this)._M_next).write(0_usize);
        (&raw mut (*this)._M_indexing).write(0);
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_format_parse_context_char_;
        return (*this)._M_begin;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_format_parse_context_char_;
        return (*this)._M_end;
    }
    pub unsafe fn advance_to(this: LvalueRef<Self>, mut it: *const libc::c_char) {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        (*this)._M_begin = it;
    }
    pub unsafe fn next_arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this), 1);
        return (*this)._M_next.postfix_inc();
    }
    pub unsafe fn check_arg_id(this: LvalueRef<Self>, mut _a0: usize) {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this), 2);
    }
    unsafe fn _M_set_indexing(this: LvalueRef<Self>, mut indexing: i32) {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        if (((*this)._M_indexing) != (0)) && (((*this)._M_indexing) != (indexing)) {
            __throw_format_error_166(
                c"format error: conflicting indexing style in format string".as_ptr(),
            );
        }
        (*this)._M_indexing = indexing;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_bool__char_ {
    pub __base: std___format___integer_formatter_char___s__,
}
impl std_formatter_bool__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: bool,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_bool__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if (((*this).__base._M_spec.type_ as i32) != (('s' as libc::c_char) as i32))
            && (((*this).__base._M_spec.type_ as i32) != (0))
        {
            return std___format___integer_formatter_char___s__::_M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) ,   value as u32   , LvalueRef ::bind ( context ) , ) ;
        }
        object!(
            name,
            std_basic_string_view_char__std_char_traits_char__::constructor_4(if value {
                c"true".as_ptr()
            } else {
                c"false".as_ptr()
            })
        );
        object!(text, Vec<libc::c_char>, |text| {
            temporary!(__tmp_125: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _first: *const libc::c_char =
                    std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                        &raw const name,
                    ));
                let _last: *const libc::c_char =
                    std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                        &raw const name,
                    ));
                temporary!(__tmp_125 = CxxAllocator::zero_init());
                basic_string_construct_167(text, _first, _last, LvalueRef::bind(&mut __tmp_125))
            }
        });
        return std___format___integer_formatter_char___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , basic_string_convert_168 ( LvalueRef ::bind ( & text ) , ) , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_bool__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_bool__char_ {
                __base: <std___format___integer_formatter_char___s__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_char__char_ {
    pub __base: std___format___integer_formatter_char___c__,
}
impl std_formatter_char__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_char__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if (((*this).__base._M_spec.type_ as i32) == (('c' as libc::c_char) as i32))
            || (((*this).__base._M_spec.type_ as i32) == (('?' as libc::c_char) as i32))
            || (((*this).__base._M_spec.type_ as i32) == (0))
        {
            return std___format___integer_formatter_char___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , c , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_char___c__::_M_format_value_5_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) ,   c as u8   , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_char__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_char__char_ {
                __base: <std___format___integer_formatter_char___c__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter___int128__char_ {
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter___int128__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter___int128__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___d__::_M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter___int128__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_unsigned___int128__char_ {
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter_unsigned___int128__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_unsigned___int128__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___d__::_M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_unsigned___int128__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_unsigned___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_float__char_ {
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_float__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_float__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___float_formatter_char_::_M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_float__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_float__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_double__char_ {
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_double__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_double__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___float_formatter_char_::_M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_double__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_long_double__char_ {
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_long_double__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_long_double__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___float_formatter_char_::_M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_long_double__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_long_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    pub __base: std___format___string_formatter_char_,
}
impl std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr()
            as *const std_formatter_std_basic_string_view_char__std_char_traits_char____char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___string_formatter_char_::format_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(&raw const text ) , ) , std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(&raw const text ) , ) ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
                __base: <std___format___string_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_const_void_ptr__char_ {
    _M_spec: std___format___spec,
}
impl std_formatter_const_void_ptr__char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std_formatter_const_void_ptr__char_;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::type_(LvalueRef::bind(&raw mut parser), c"pP".as_ptr());
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut pointer: *const ::libc::c_void,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_const_void_ptr__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut buffer: [libc::c_char; 18] = [0 as libc::c_char; 18];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 18]>()) as isize);
        let mut begin: *mut libc::c_char = __write_digits_169(
            end,
            (pointer as u64) as u128,
            16_u32,
            ((*this)._M_spec.type_ as i32) == (('P' as libc::c_char) as i32),
        );
        (*(*begin.prefix_dec())) =
            if ((*this)._M_spec.type_ as i32) == (('P' as libc::c_char) as i32) {
                'X' as libc::c_char
            } else {
                'x' as libc::c_char
            };
        (*(*begin.prefix_dec())) = '0' as libc::c_char;
        return __write_number_170(
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            },
            2_usize,
            true,
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
}
impl Default for std_formatter_const_void_ptr__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_const_void_ptr__char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : *const ::libc::c_void , _M_format : Option<unsafe fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,*const ::libc::c_void ,)> , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { pub unsafe fn format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle  ; let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;   { let _arg2: *const ::libc::c_void  = ( * this ) . _M_object ; (   ( * this ) . _M_format   ) .unwrap() ( LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , _arg2 , ) }   ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : std::ptr::null() , _M_format : None , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind , _M_char : libc::c_char , _M_signed : i128 , _M_unsigned : u128 , _M_real : f64 , _M_text : std_basic_string_view_char__std_char_traits_char__ , _M_pointer : *const ::libc::c_void , _M_handle : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ; let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; ;
;
switch! ( match ( * this ) . _M_kind { __v if __v == std___format___kind_none  => { __invalid_arg_id_171 ( ) ;
}, __v if __v == std___format___kind_boolean  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6__Bool (   ( ( * this ) . _M_unsigned ) != ( 0_u128 )   , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_character  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_char ( ( * this ) . _M_char , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_integer || __v == std___format___kind_long_integer || __v == std___format___kind_widest_integer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6___int128 ( ( * this ) . _M_signed , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_integer || __v == std___format___kind_unsigned_long_integer || __v == std___format___kind_unsigned_widest_integer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_unsigned___int128 ( ( * this ) . _M_unsigned , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_single  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_float (   ( * this ) . _M_real as f32   , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_real  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_double ( ( * this ) . _M_real , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_long_real  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_long_double ( ( * this ) . _M_real , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_c_string || __v == std___format___kind_string  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_class_std_basic_string_view_char_ ( ( * this ) . _M_text , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_pointer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_const_void_ptr ( ( * this ) . _M_pointer , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_handle  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::format ( LvalueRef::bind(&raw const ( * this ) . _M_handle ) , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
},  _ => {} } ) ;
} pub unsafe fn _S_make_3_long ( value: LvalueRef<i64 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut i64  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ( ::std::mem::size_of::<i64>() ) <= ( ::std::mem::size_of::<i32>() )   { std___format___kind_integer } else { if   ( ::std::mem::size_of::<i64>() ) <= ( ::std::mem::size_of::<i64>() )   { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed =   ( * value ) as i128   ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_int ( value: LvalueRef<i32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut i32  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i32>() )   { std___format___kind_integer } else { if   ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i64>() )   { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed =   ( * value ) as i128   ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_unsigned_int ( value: LvalueRef<u32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut u32  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ( ::std::mem::size_of::<u32>() ) <= ( ::std::mem::size_of::<i32>() )   { std___format___kind_unsigned_integer } else { if   ( ::std::mem::size_of::<u32>() ) <= ( ::std::mem::size_of::<i64>() )   { std___format___kind_unsigned_long_integer } else { std___format___kind_unsigned_widest_integer } } ;
arg . _M_unsigned =   ( * value ) as u128   ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_const_char_ptr ( value: LvalueRef<*const libc::c_char >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut *const libc::c_char  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v,   * value   ) ;
__v } ;
} } } } } } } } return arg ;
} pub unsafe fn _S_make_3_const_unsigned_int ( value: LvalueRef<Const<u32 >>, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *const u32  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ( ::std::mem::size_of::<u32>() ) <= ( ::std::mem::size_of::<i32>() )   { std___format___kind_unsigned_integer } else { if   ( ::std::mem::size_of::<u32>() ) <= ( ::std::mem::size_of::<i64>() )   { std___format___kind_unsigned_long_integer } else { std___format___kind_unsigned_widest_integer } } ;
arg . _M_unsigned =   ( * value ) as u128   ;
} } } } } return arg ;
} pub unsafe fn _M_visit_4_class__lambda_at_format_1314_23_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) -> usize { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ; let visitor =  visitor.as_ptr() as *mut FnPtr<Generic>  ; ;
;
'switch: { match { ( * this ) . _M_kind  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { return ( * visitor ) .spec::<fn(bool ,) -> usize >(0) .call (   ( ( * this ) . _M_unsigned ) != ( 0_u128 )   , ) ;
}, __v if __v == std___format___kind_character  => { return ( * visitor ) .spec::<fn(libc::c_char ,) -> usize >(1) .call ( ( * this ) . _M_char , ) ;
}, __v if __v == std___format___kind_integer  => { return ( * visitor ) .spec::<fn(i32 ,) -> usize >(2) .call (   ( * this ) . _M_signed as i32   , ) ;
}, __v if __v == std___format___kind_unsigned_integer  => { return ( * visitor ) .spec::<fn(u32 ,) -> usize >(3) .call (   ( * this ) . _M_unsigned as u32   , ) ;
}, __v if __v == std___format___kind_long_integer  => { return ( * visitor ) .spec::<fn(i64 ,) -> usize >(4) .call (   ( * this ) . _M_signed as i64   , ) ;
}, __v if __v == std___format___kind_unsigned_long_integer  => { return ( * visitor ) .spec::<fn(u64 ,) -> usize >(5) .call (   ( * this ) . _M_unsigned as u64   , ) ;
}, __v if __v == std___format___kind_widest_integer  => { return ( * visitor ) .spec::<fn(i128 ,) -> usize >(6) .call ( ( * this ) . _M_signed , ) ;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { return ( * visitor ) .spec::<fn(u128 ,) -> usize >(7) .call ( ( * this ) . _M_unsigned , ) ;
}, __v if __v == std___format___kind_single  => { return ( * visitor ) .spec::<fn(f32 ,) -> usize >(8) .call (   ( * this ) . _M_real as f32   , ) ;
}, __v if __v == std___format___kind_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(9) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_long_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(10) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_c_string  => { return ( * visitor ) .spec::<fn(*const libc::c_char ,) -> usize >(11) .call ( std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(&raw const ( * this ) . _M_text ) , ) , ) ;
}, __v if __v == std___format___kind_string  => { return ( * visitor ) .spec::<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize >(12) .call ( ( * this ) . _M_text , ) ;
}, __v if __v == std___format___kind_pointer  => { return ( * visitor ) .spec::<fn(*const ::libc::c_void ,) -> usize >(13) .call ( ( * this ) . _M_pointer , ) ;
}, __v if __v == std___format___kind_handle  => { return ( * visitor ) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle ,) -> usize >(14) .call ( ( * this ) . _M_handle , ) ;
},  _ => {} } } ;
return ( * visitor ) .spec::<fn(std_monostate ,) -> usize >(15) .call ( <std_monostate >::default() , ) ;
} unsafe fn _S_format_6__Bool ( mut value : bool , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_bool__char_ = <std_formatter_bool__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___s__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_bool__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_char ( mut value : libc::c_char , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_char__char_ = <std_formatter_char__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___c__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_char__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6___int128 ( mut value : i128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter___int128__char_ = <std_formatter___int128__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_unsigned___int128 ( mut value : u128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_unsigned___int128__char_ = <std_formatter_unsigned___int128__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_unsigned___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_float ( mut value : f32 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_float__char_ = <std_formatter_float__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_float__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_double__char_ = <std_formatter_double__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_long_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_long_double__char_ = <std_formatter_long_double__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_long_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_class_std_basic_string_view_char_ ( mut value : std_basic_string_view_char__std_char_traits_char__ , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_std_basic_string_view_char__std_char_traits_char____char_ = <std_formatter_std_basic_string_view_char__std_char_traits_char____char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___string_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_std_basic_string_view_char__std_char_traits_char____char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_const_void_ptr ( mut value : *const ::libc::c_void , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_const_void_ptr__char_ = <std_formatter_const_void_ptr__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std_formatter_const_void_ptr__char_::parse ( LvalueRef::bind(&raw mut formatter ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_const_void_ptr__char_::format_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind_none , _M_char : (0 as libc::c_char) , _M_signed : 0_i128 , _M_unsigned : 0_u128 , _M_real : 0_f64 , _M_text : <std_basic_string_view_char__std_char_traits_char__ >::default() , _M_pointer : std::ptr::null() , _M_handle : <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle >::default() , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_1(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ >>, ) { let store =  store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_  ; (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(  2_u64 as usize   ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_2(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ >>, ) { let store =  store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_  ; (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(  1_u64 as usize   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , _M_size : usize , }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn get ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this =  this.as_ptr() as *const std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ; return if   ( i ) < ( ( * this ) . _M_size )   {   * ( * this ) . _M_args . offset ( ( i ) as isize )   } else { <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() } ;
} }
impl Default for std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { unsafe { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : std::ptr::null() , _M_size : 0_usize , } } } }
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { _M_args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , _M_out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , _M_locale : *const libc::c_char , }
impl std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { pub unsafe fn constructor_1(this: *mut Self, mut args: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , mut out: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , mut loc: *const libc::c_char , ) { (&raw mut (*this)._M_args).write(args ); (&raw mut (*this)._M_out).write(out ); (&raw mut (*this)._M_locale).write(loc ); } pub unsafe fn arg ( this: LvalueRef<Const<Self>> , mut id : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this =  this.as_ptr() as *const std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; return std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::get ( LvalueRef::bind(&raw const ( * this ) . _M_args ) , id , ) ;
} pub unsafe fn out ( this: LvalueRef<Self> , ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this =  this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; return ( * this ) . _M_out ;
} pub unsafe fn advance_to ( this: LvalueRef<Self> , mut it : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this =  this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; ( * this ) . _M_out = it ;
} }
pub unsafe fn __unmatched_left_brace_172() {
    __throw_format_error_166(c"format error: unmatched \'{\' in format string".as_ptr());
}
pub unsafe fn __invalid_arg_id_171() {
    __throw_format_error_166(c"format error: invalid arg-id in format string".as_ptr());
}
pub unsafe fn __invalid_spec_173() {
    __throw_format_error_166(c"format error: failed to parse format-spec".as_ptr());
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___format___code_point {
    pub value: u32,
    pub size: i32,
}
pub unsafe fn __decode_174(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut i: usize,
) -> std___format___code_point {
    let mut unit: FnPtr<fn(usize) -> u32> = lambda!(
        {
            let text: *mut std_basic_string_view_char__std_char_traits_char__ = &mut text;
        },
        |mut j: usize| -> u32 {
            return if (j)
                < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    &raw const (*text),
                ))) {
                ((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const (*text)),
                    j,
                ))
                .as_ptr() as *const libc::c_char)) as u8) as u32
            } else {
                0_u32
            };
        }
    );
    let mut first: u32 = unit.call(i);
    {
        let mut size: i32 = if (first) < (194_u32) {
            1
        } else {
            if (first) < (224_u32) {
                2
            } else {
                if (first) < (240_u32) {
                    3
                } else {
                    if (first) < (245_u32) { 4 } else { 1 }
                }
            }
        };
        if (size) == (1) {
            return std___format___code_point {
                value: if (first) < (128_u32) {
                    first
                } else {
                    65533_u32
                },
                size: 1,
            };
        }
        let mut value: u32 = (first) & (((127) >> (size)) as u32);
        {
            let mut j: i32 = 1;
            'loop_: while (j) < (size) {
                'for_body: {
                    let mut next: u32 = unit.call((i).wrapping_add(j as usize));
                    if ((next) & (192_u32)) != (128_u32) {
                        return std___format___code_point {
                            value: 65533_u32,
                            size: j,
                        };
                    }
                    value = ((value) << (6)) | ((next) & (63_u32));
                }
                j.prefix_inc();
            }
        }
        let mut valid: bool = ((size) == (2))
            || (((size) == (3))
                && ((value) >= (2048_u32))
                && (((value) < (55296_u32)) || ((value) > (57343_u32))))
            || (((size) == (4)) && ((value) >= (65536_u32)) && ((value) <= (1114111_u32)));
        return std___format___code_point {
            value: if valid { value } else { 65533_u32 },
            size: size,
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __append_175(out: LvalueRef<Vec<libc::c_char>>, mut c: u32) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    if ((c) < (128_u32)) || ((::std::mem::size_of::<libc::c_char>()) != (1_usize)) {
        {
            let mut __tmp_126 = { c as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_126);
            (*out).push(0)
        };
    } else if (c) < (2048_u32) {
        {
            let mut __tmp_127 = { ((192_u32) | ((c) >> (6))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_127);
            (*out).push(0)
        };
        {
            let mut __tmp_128 = { ((128_u32) | ((c) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_128);
            (*out).push(0)
        };
    } else if (c) < (65536_u32) {
        {
            let mut __tmp_129 = { ((224_u32) | ((c) >> (12))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_129);
            (*out).push(0)
        };
        {
            let mut __tmp_130 = { ((128_u32) | (((c) >> (6)) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_130);
            (*out).push(0)
        };
        {
            let mut __tmp_131 = { ((128_u32) | ((c) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_131);
            (*out).push(0)
        };
    } else {
        {
            let mut __tmp_132 = { ((240_u32) | ((c) >> (18))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_132);
            (*out).push(0)
        };
        {
            let mut __tmp_133 = { ((128_u32) | (((c) >> (12)) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_133);
            (*out).push(0)
        };
        {
            let mut __tmp_134 = { ((128_u32) | (((c) >> (6)) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_134);
            (*out).push(0)
        };
        {
            let mut __tmp_135 = { ((128_u32) | ((c) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_135);
            (*out).push(0)
        };
    }
}
pub unsafe fn __is_wide_176(mut c: u32) -> bool {
    return ((c) >= (4352_u32))
        && (((c) <= (4447_u32))
            || (((c) >= (8986_u32)) && ((c) <= (8987_u32)))
            || ((c) == (9001_u32))
            || ((c) == (9002_u32))
            || (((c) >= (9193_u32)) && ((c) <= (9196_u32)))
            || ((c) == (9200_u32))
            || ((c) == (9203_u32))
            || (((c) >= (9725_u32)) && ((c) <= (9726_u32)))
            || (((c) >= (9748_u32)) && ((c) <= (9749_u32)))
            || (((c) >= (9800_u32)) && ((c) <= (9811_u32)))
            || ((c) == (9855_u32))
            || ((c) == (9875_u32))
            || ((c) == (9889_u32))
            || (((c) >= (9898_u32)) && ((c) <= (9899_u32)))
            || (((c) >= (9917_u32)) && ((c) <= (9918_u32)))
            || (((c) >= (9924_u32)) && ((c) <= (9925_u32)))
            || ((c) == (9934_u32))
            || ((c) == (9940_u32))
            || ((c) == (9962_u32))
            || (((c) >= (9970_u32)) && ((c) <= (9971_u32)))
            || ((c) == (9973_u32))
            || ((c) == (9978_u32))
            || ((c) == (9981_u32))
            || ((c) == (9989_u32))
            || (((c) >= (9994_u32)) && ((c) <= (9995_u32)))
            || ((c) == (10024_u32))
            || ((c) == (10060_u32))
            || ((c) == (10062_u32))
            || (((c) >= (10067_u32)) && ((c) <= (10069_u32)))
            || ((c) == (10071_u32))
            || (((c) >= (10133_u32)) && ((c) <= (10135_u32)))
            || ((c) == (10160_u32))
            || ((c) == (10175_u32))
            || (((c) >= (11035_u32)) && ((c) <= (11036_u32)))
            || ((c) == (11088_u32))
            || ((c) == (11093_u32))
            || (((c) >= (11904_u32)) && ((c) <= (12350_u32)))
            || (((c) >= (12353_u32)) && ((c) <= (19903_u32)))
            || (((c) >= (19968_u32)) && ((c) <= (42191_u32)))
            || (((c) >= (43360_u32)) && ((c) <= (43391_u32)))
            || (((c) >= (44032_u32)) && ((c) <= (55203_u32)))
            || (((c) >= (63744_u32)) && ((c) <= (64255_u32)))
            || (((c) >= (65040_u32)) && ((c) <= (65049_u32)))
            || (((c) >= (65072_u32)) && ((c) <= (65135_u32)))
            || (((c) >= (65280_u32)) && ((c) <= (65376_u32)))
            || (((c) >= (65504_u32)) && ((c) <= (65510_u32)))
            || (((c) >= (94176_u32)) && ((c) <= (101631_u32)))
            || (((c) >= (110576_u32)) && ((c) <= (111359_u32)))
            || ((c) == (126980_u32))
            || ((c) == (127183_u32))
            || ((c) == (127374_u32))
            || (((c) >= (127377_u32)) && ((c) <= (127386_u32)))
            || (((c) >= (127488_u32)) && ((c) <= (127776_u32)))
            || (((c) >= (127789_u32)) && ((c) <= (127797_u32)))
            || (((c) >= (127799_u32)) && ((c) <= (127868_u32)))
            || (((c) >= (127870_u32)) && ((c) <= (127891_u32)))
            || (((c) >= (127904_u32)) && ((c) <= (127946_u32)))
            || (((c) >= (127951_u32)) && ((c) <= (127955_u32)))
            || (((c) >= (127968_u32)) && ((c) <= (127984_u32)))
            || ((c) == (127988_u32))
            || (((c) >= (127992_u32)) && ((c) <= (128062_u32)))
            || ((c) == (128064_u32))
            || (((c) >= (128066_u32)) && ((c) <= (128252_u32)))
            || (((c) >= (128255_u32)) && ((c) <= (128317_u32)))
            || (((c) >= (128331_u32)) && ((c) <= (128334_u32)))
            || (((c) >= (128336_u32)) && ((c) <= (128359_u32)))
            || ((c) == (128378_u32))
            || (((c) >= (128405_u32)) && ((c) <= (128406_u32)))
            || ((c) == (128420_u32))
            || (((c) >= (128507_u32)) && ((c) <= (128591_u32)))
            || (((c) >= (128640_u32)) && ((c) <= (128709_u32)))
            || ((c) == (128716_u32))
            || (((c) >= (128720_u32)) && ((c) <= (128722_u32)))
            || (((c) >= (128725_u32)) && ((c) <= (128727_u32)))
            || (((c) >= (128732_u32)) && ((c) <= (128735_u32)))
            || (((c) >= (128747_u32)) && ((c) <= (128748_u32)))
            || (((c) >= (128756_u32)) && ((c) <= (128764_u32)))
            || (((c) >= (128992_u32)) && ((c) <= (129003_u32)))
            || ((c) == (129008_u32))
            || (((c) >= (129292_u32)) && ((c) <= (129338_u32)))
            || (((c) >= (129340_u32)) && ((c) <= (129349_u32)))
            || (((c) >= (129351_u32)) && ((c) <= (129535_u32)))
            || (((c) >= (129648_u32)) && ((c) <= (129791_u32)))
            || (((c) >= (131072_u32)) && ((c) <= (196605_u32)))
            || (((c) >= (196608_u32)) && ((c) <= (262141_u32))));
}
pub unsafe fn __extends_grapheme_177(mut c: u32) -> bool {
    return ((c) >= (768_u32))
        && (((c) <= (879_u32))
            || (((c) >= (1155_u32)) && ((c) <= (1161_u32)))
            || (((c) >= (1425_u32)) && ((c) <= (1469_u32)))
            || ((c) == (1471_u32))
            || ((c) == (1473_u32))
            || ((c) == (1474_u32))
            || ((c) == (1476_u32))
            || ((c) == (1477_u32))
            || ((c) == (1479_u32))
            || (((c) >= (1552_u32)) && ((c) <= (1562_u32)))
            || (((c) >= (1611_u32)) && ((c) <= (1631_u32)))
            || ((c) == (1648_u32))
            || (((c) >= (1750_u32)) && ((c) <= (1756_u32)))
            || (((c) >= (1759_u32)) && ((c) <= (1764_u32)))
            || (((c) >= (2304_u32)) && ((c) <= (2307_u32)))
            || (((c) >= (2362_u32)) && ((c) <= (2364_u32)))
            || (((c) >= (2366_u32)) && ((c) <= (2383_u32)))
            || ((c) == (3633_u32))
            || (((c) >= (3636_u32)) && ((c) <= (3642_u32)))
            || (((c) >= (3655_u32)) && ((c) <= (3662_u32)))
            || (((c) >= (4448_u32)) && ((c) <= (4607_u32)))
            || (((c) >= (6832_u32)) && ((c) <= (6862_u32)))
            || (((c) >= (7616_u32)) && ((c) <= (7679_u32)))
            || ((c) == (8204_u32))
            || ((c) == (8205_u32))
            || (((c) >= (8400_u32)) && ((c) <= (8432_u32)))
            || (((c) >= (12330_u32)) && ((c) <= (12335_u32)))
            || ((c) == (12441_u32))
            || ((c) == (12442_u32))
            || (((c) >= (65024_u32)) && ((c) <= (65039_u32)))
            || (((c) >= (65056_u32)) && ((c) <= (65071_u32)))
            || (((c) >= (127995_u32)) && ((c) <= (127999_u32)))
            || (((c) >= (917536_u32)) && ((c) <= (917631_u32)))
            || (((c) >= (917760_u32)) && ((c) <= (917999_u32))));
}
pub unsafe fn __truncate_178(
    text: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    mut limit: usize,
) -> usize {
    let text = text.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let mut width: usize = 0_usize;
    let mut i: usize = 0_usize;
    let mut joined: bool = false;
    let mut flag: bool = false;
    'loop_: while (i)
        < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
            &raw const (*text),
        )))
    {
        let mut c: std___format___code_point = __decode_174(*text, i);
        let mut region: bool = ((c.value) >= (127462_u32)) && ((c.value) <= (127487_u32));
        if ((i) == (0_usize))
            || (!((__extends_grapheme_177(c.value)) || (joined) || ((region) && (flag))))
        {
            let mut added: usize = if __is_wide_176(c.value) { 2 } else { 1 } as usize;
            if (added) > ((limit).wrapping_sub(width)) {
                (*text) = std_basic_string_view_char__std_char_traits_char__::substr(
                    LvalueRef::bind(&raw const (*text)),
                    0_usize,
                    i,
                );
                break;
            }
            width = (width).wrapping_add(added);
            flag = region;
        } else {
            flag = false;
        }
        joined = (c.value) == (8205_u32);
        i = (i).wrapping_add(c.size as usize);
    }
    return width;
}
pub unsafe fn __pad_179(out: LvalueRef<Vec<libc::c_char>>, mut n: usize, mut fill: u32) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    'loop_: while (n) != (0_usize) {
        'for_body: {
            __append_175(LvalueRef::bind(out), fill);
        }
        n.prefix_dec();
    }
}
pub unsafe fn __int_from_arg_180(
    arg: LvalueRef<Const<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >>,
) -> usize {
    let arg =  arg.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ;
    return {
        temporary!(__tmp_136: FnPtr<Generic> = ZeroInitialization::zero_init());
        {
            let __object = &raw const (*arg);
            temporary!(__tmp_136 = lambda! ( Generic , { } , | mut value : bool , | -> usize { ;
;
{ { } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : libc::c_char , | -> usize { ;
;
{ { } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { if   ( value ) >= ( 0 )   { return   value as usize   ;
} } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u32 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_u32 )   { return   value as usize   ;
} } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i64 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_i64 )   { return   value as usize   ;
} } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u64 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_u64 )   { return   value as usize   ;
} } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i128 , | -> usize { ;
;
{ { } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u128 , | -> usize { ;
;
{ { } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f32 , | -> usize { ;
;
{ { } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const libc::c_char , | -> usize { ;
;
{ { } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_string_view_char__std_char_traits_char__ , | -> usize { ;
;
{ { } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const ::libc::c_void , | -> usize { ;
;
{ { } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , | -> usize { ;
;
{ { } } __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_monostate , | -> usize { ;
;
{ __invalid_arg_id_171 ( ) ;
} __throw_format_error_166 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } ) );
            std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_visit_4_class__lambda_at_format_1314_23_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_136 ) , )
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___spec {
    pub fill: u32,
    pub align: libc::c_char,
    pub sign: libc::c_char,
    pub alternate: bool,
    pub zero: bool,
    pub localized: bool,
    pub width_is_arg: bool,
    pub has_width: bool,
    pub precision_is_arg: bool,
    pub has_precision: bool,
    pub width: usize,
    pub precision: usize,
    pub type_: libc::c_char,
}
impl std___format___spec {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.as_ptr() as *const std___format___spec;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            temporary!(__tmp_137: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            if (*this).width_is_arg {
                {
                    temporary!(__tmp_137 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . width , ) );
                    __int_from_arg_180(LvalueRef::bind(&mut __tmp_137))
                }
            } else {
                (*this).width
            }
        };
    }
    pub unsafe fn _M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.as_ptr() as *const std___format___spec;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            temporary!(__tmp_138: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            if (*this).precision_is_arg {
                {
                    temporary!(__tmp_138 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . precision , ) );
                    __int_from_arg_180(LvalueRef::bind(&mut __tmp_138))
                }
            } else {
                (*this).precision
            }
        };
    }
}
impl Default for std___format___spec {
    fn default() -> Self {
        unsafe {
            std___format___spec {
                fill: ((' ' as libc::c_char) as u32),
                align: (0 as libc::c_char),
                sign: (0 as libc::c_char),
                alternate: false,
                zero: false,
                localized: false,
                width_is_arg: false,
                has_width: false,
                precision_is_arg: false,
                has_precision: false,
                width: 0_usize,
                precision: 0_usize,
                type_: (0 as libc::c_char),
            }
        }
    }
}
pub unsafe fn __is_digit_181(mut c: libc::c_char) -> bool {
    return ((c as i32) >= (('0' as libc::c_char) as i32))
        && ((c as i32) <= (('9' as libc::c_char) as i32));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___spec_parser_char_ {
    pub context: *mut std_basic_format_parse_context_char_,
    pub first: *const libc::c_char,
    pub last: *const libc::c_char,
    pub spec: std___format___spec,
}
impl std___format___spec_parser_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) {
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        (&raw mut (*this).context).write(context);
        (&raw mut (*this).first).write(std_basic_format_parse_context_char_::begin(
            LvalueRef::bind(&raw const (*context)),
        ));
        (&raw mut (*this).last).write(std_basic_format_parse_context_char_::end(LvalueRef::bind(
            &raw const (*context),
        )));
        (&raw mut (*this).spec).write(<std___format___spec>::default());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___format___spec_parser_char_;
        return (((*this).first) == ((*this).last))
            || (((*(*this).first) as i32) == (('}' as libc::c_char) as i32));
    }
    pub unsafe fn to_align(mut c: libc::c_char) -> libc::c_char {
        return if ((c as i32) == (('<' as libc::c_char) as i32))
            || ((c as i32) == (('>' as libc::c_char) as i32))
            || ((c as i32) == (('^' as libc::c_char) as i32))
        {
            c as libc::c_char
        } else {
            '\0' as libc::c_char
        };
    }
    pub unsafe fn fill_and_align(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if (std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())))
            || (((*(*this).first) as i32) == (('{' as libc::c_char) as i32))
        {
            return;
        }
        object!(
            text,
            std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                (*this).first,
                (*this).last
            )
        );
        let mut c: std___format___code_point = __decode_174(text, 0_usize);
        let mut size: usize = c.size as usize;
        if ((size)
            < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const text,
            ))))
            && (std___format___spec_parser_char_::to_align(
                *((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const text),
                    size,
                ))
                .as_ptr() as *const libc::c_char),
            ) != 0)
        {
            (*this).spec.fill = c.value;
            (*this).spec.align = std___format___spec_parser_char_::to_align(
                *((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const text),
                    size,
                ))
                .as_ptr() as *const libc::c_char),
            );
            (*this).first = ((*this).first).wrapping_add((size).wrapping_add(1_usize) as usize);
        } else if std___format___spec_parser_char_::to_align(*(*this).first) != 0 {
            (*this).spec.align = std___format___spec_parser_char_::to_align(*(*this).first);
            (*this).first.prefix_inc();
        }
    }
    pub unsafe fn sign(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if (!(std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const()))))
            && ((((*(*this).first) as i32) == (('+' as libc::c_char) as i32))
                || (((*(*this).first) as i32) == (('-' as libc::c_char) as i32))
                || (((*(*this).first) as i32) == ((' ' as libc::c_char) as i32)))
        {
            (*this).spec.sign = (*(*this).first) as libc::c_char;
            (*this).first.prefix_inc();
        }
    }
    pub unsafe fn flag(this: LvalueRef<Self>, mut c: libc::c_char) -> bool {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if (std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())))
            || (((*(*this).first) as i32) != (c as i32))
        {
            return false;
        }
        (*this).first.prefix_inc();
        return true;
    }
    pub unsafe fn integer(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        let mut value: usize = 0_usize;
        'loop_: while (((*this).first) != ((*this).last)) && (__is_digit_181(*(*this).first)) {
            'for_body: {
                value = ((value).wrapping_mul(10_usize)).wrapping_add(
                    (((*(*this).first) as i32) - (('0' as libc::c_char) as i32)) as usize,
                );
                if (value) > (65535_usize) {
                    __throw_format_error_166(
                        c"format error: invalid width or precision in format-spec".as_ptr(),
                    );
                }
            }
            (*this).first.prefix_inc();
        }
        return value;
    }
    pub unsafe fn width_or_precision(
        this: LvalueRef<Self>,
        value: LvalueRef<usize>,
        is_arg: LvalueRef<bool>,
    ) -> bool {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        let value = value.as_ptr() as *mut usize;
        let is_arg = is_arg.as_ptr() as *mut bool;
        if ((*this).first) == ((*this).last) {
            return false;
        }
        if __is_digit_181(*(*this).first) {
            (*value) = std___format___spec_parser_char_::integer(LvalueRef::bind(this));
            return true;
        }
        if ((*(*this).first) as i32) != (('{' as libc::c_char) as i32) {
            return false;
        }
        (*is_arg) = true;
        (*this).first.prefix_inc();
        if ((*this).first) == ((*this).last) {
            __unmatched_left_brace_172();
        }
        if ((*(*this).first) as i32) == (('}' as libc::c_char) as i32) {
            (*value) = std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(
                &raw mut (*(*this).context),
            ));
        } else {
            (*value) = std___format___spec_parser_char_::arg_id(LvalueRef::bind(this));
            if (((*this).first) == ((*this).last))
                || (((*(*this).first) as i32) != (('}' as libc::c_char) as i32))
            {
                __invalid_arg_id_171();
            }
        }
        (*this).first.prefix_inc();
        return true;
    }
    pub unsafe fn arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        let mut id: usize = 0_usize;
        if (((*this).first) == ((*this).last)) || (!(__is_digit_181(*(*this).first))) {
            __invalid_arg_id_171();
        }
        if ((*(*this).first) as i32) == (('0' as libc::c_char) as i32) {
            (*this).first.prefix_inc();
        } else {
            'loop_: while (((*this).first) != ((*this).last)) && (__is_digit_181(*(*this).first)) {
                'for_body: {
                    id = ((id).wrapping_mul(10_usize)).wrapping_add(
                        (((*(*this).first) as i32) - (('0' as libc::c_char) as i32)) as usize,
                    );
                    if (id) > (65535_usize) {
                        __invalid_arg_id_171();
                    }
                }
                (*this).first.prefix_inc();
            }
        }
        std_basic_format_parse_context_char_::check_arg_id(
            LvalueRef::bind(&raw mut (*(*this).context)),
            id,
        );
        return id;
    }
    pub unsafe fn width(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())) {
            return;
        }
        if ((*(*this).first) as i32) == (('0' as libc::c_char) as i32) {
            __throw_format_error_166(
                c"format error: width must be non-zero in format string".as_ptr(),
            );
        }
        (*this).spec.has_width = {
            let _value: *mut usize = &mut (*this).spec.width;
            let _is_arg: *mut bool = &mut (*this).spec.width_is_arg;
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this),
                LvalueRef::bind(_value),
                LvalueRef::bind(_is_arg),
            )
        };
    }
    pub unsafe fn precision(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if !(std___format___spec_parser_char_::flag(LvalueRef::bind(this), '.' as libc::c_char)) {
            return;
        }
        if !({
            let _value: *mut usize = &mut (*this).spec.precision;
            let _is_arg: *mut bool = &mut (*this).spec.precision_is_arg;
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this),
                LvalueRef::bind(_value),
                LvalueRef::bind(_is_arg),
            )
        }) {
            __throw_format_error_166(
                c"format error: missing precision after \'.\' in format string".as_ptr(),
            );
        }
        (*this).spec.has_precision = true;
    }
    pub unsafe fn type_(this: LvalueRef<Self>, mut types: *const libc::c_char) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())) {
            return;
        }
        'loop_: while ((*types) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                if ((*(*this).first) as i32) == ((*types) as i32) {
                    (*this).spec.type_ = *types;
                    (*this).first.prefix_inc();
                    break 'loop_;
                }
            }
            types.prefix_inc();
        }
        if !(std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const()))) {
            __invalid_spec_173();
        }
    }
}
pub unsafe fn __write_padded_182(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut text_width: usize,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
    mut align: libc::c_char,
    mut fill: u32,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
    let spec = spec.as_ptr() as *const std___format___spec;
    let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
    let mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind(&raw mut ( * context ) ) , ) ;
    if (width) <= (text_width) {
        {
            let mut __begin0: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    &raw const text,
                ));
            let mut __end0: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    &raw const text,
                ));
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let mut c: libc::c_char = *__begin0;
                {
                    temporary!(__tmp_139: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
                    std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_139 = std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , LvalueRef ::bind ( & c ) , )
                };
            }
        }
        return out;
    }
    let mut padding: usize = (width).wrapping_sub(text_width);
    let mut before: usize = if (align as i32) == (('>' as libc::c_char) as i32) {
        padding
    } else {
        if (align as i32) == (('^' as libc::c_char) as i32) {
            (padding).wrapping_div(2_usize)
        } else {
            0_usize
        }
    };
    let mut padded: Vec<libc::c_char> = vec![0];
    let _dtor_padded = DestroyGuard::new(&raw mut padded);
    __pad_179(LvalueRef::bind(&mut padded), before, fill);
    basic_string_append_183(LvalueRef::bind(&mut padded), LvalueRef::bind(&text));
    __pad_179(
        LvalueRef::bind(&mut padded),
        (padding).wrapping_sub(before),
        fill,
    );
    {
        let mut __begin0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((padded).as_mut_ptr());
        let mut __end0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((padded).as_mut_ptr().add((padded).len() - 1));
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char =
                *((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char);
            {
                temporary!(__tmp_140: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
                std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_140 = std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , LvalueRef ::bind ( & c ) , )
            };
        }
    }
    return out;
}
pub unsafe fn __write_number_170(
    mut number: std_basic_string_view_char__std_char_traits_char__,
    mut prefix: usize,
    mut pads_with_zeros: bool,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
    let spec = spec.as_ptr() as *const std___format___spec;
    object!(text, Vec<libc::c_char>, |text| {
        temporary!(__tmp_141: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _first: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    &raw const number,
                ));
            let _last: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    &raw const number,
                ));
            temporary!(__tmp_141 = CxxAllocator::zero_init());
            basic_string_construct_167(text, _first, _last, LvalueRef::bind(&mut __tmp_141))
        }
    });
    if (!((*spec).align != 0)) && ((*spec).zero) && (pads_with_zeros) {
        let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
        if (width) > ((text).len() - 1) {
            {
                let _self_: *mut Vec<libc::c_char> = &mut text;
                let _n: usize = (width).wrapping_sub((text).len() - 1);
                basic_string_insert_184(
                    LvalueRef::bind(_self_),
                    prefix,
                    _n,
                    ('0' as libc::c_char) as libc::c_char,
                )
            };
        }
    }
    return {
        let _text: std_basic_string_view_char__std_char_traits_char__ =
            basic_string_convert_168(LvalueRef::bind(&text));
        let _text_width: usize = (text).len() - 1;
        let _spec: *const std___format___spec = spec;
        let _align: libc::c_char = if (*spec).align != 0 {
            (*spec).align
        } else {
            '>' as libc::c_char
        };
        let _fill: u32 = if (*spec).align != 0 {
            (*spec).fill
        } else {
            32 as u32
        };
        __write_padded_182(
            _text,
            _text_width,
            LvalueRef::bind(context),
            LvalueRef::bind(_spec),
            _align,
            _fill,
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___string_formatter_char_ {
    _M_spec: std___format___spec,
}
impl std___format___string_formatter_char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___string_formatter_char_;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::precision(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::type_(LvalueRef::bind(&raw mut parser), c"s".as_ptr());
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___string_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___string_formatter_char_::_M_format_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , text , LvalueRef ::bind ( context ) , ) ;
    }
    unsafe fn _M_format_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___string_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut width: usize = 0_usize;
        if ((*this)._M_spec.has_width) || ((*this)._M_spec.has_precision) {
            width = __truncate_178(
                LvalueRef::bind(&mut text),
                if (*this)._M_spec.has_precision {
                    std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
                } else {
                    -1_i32 as usize
                },
            );
        }
        return {
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_182(
                text,
                width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
}
impl Default for std___format___string_formatter_char_ {
    fn default() -> Self {
        unsafe {
            std___format___string_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub unsafe fn __write_digits_169(
    mut end: *mut libc::c_char,
    mut value: u128,
    mut base: u32,
    mut upper: bool,
) -> *mut libc::c_char {
    let mut digit: FnPtr<fn(u32) -> libc::c_char> = lambda!(
        {
            let upper: *mut bool = &mut upper;
        },
        |mut n: u32| -> libc::c_char {
            return if (n) < (10_u32) {
                (('0' as libc::c_char) as u32).wrapping_add(n)
            } else {
                (((if *upper {
                    'A' as libc::c_char
                } else {
                    'a' as libc::c_char
                }) as u32)
                    .wrapping_add(n))
                .wrapping_sub(10_u32)
            } as libc::c_char;
        }
    );
    'loop_: while (value) > ((<u64>::MAX) as u128) {
        (*(*end.prefix_dec())) = digit.call(((value).wrapping_rem(base as u128)) as u32);
        value = (value).wrapping_div(base as u128);
    }
    let mut rest: u64 = value as u64;
    let mut __do_while = true;
    'loop_: while __do_while || ((rest) != (0_u64)) {
        __do_while = false;
        (*(*end.prefix_dec())) = digit.call(((rest).wrapping_rem(base as u64)) as u32);
        rest = (rest).wrapping_div(base as u64);
    }
    return end;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_char___s__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___s__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___integer_formatter_char___s__;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            (*if (('s' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                c"bBdoxXs".as_ptr().cast::<[libc::c_char; 8]>()
            } else {
                c"bBcdoxX".as_ptr().cast::<[libc::c_char; 8]>()
            })
            .as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        if ((*this)._M_spec.type_ as i32) == (0) {
            (*this)._M_spec.type_ = 's' as libc::c_char;
        }
        if ((('s' as libc::c_char) as i32) != (('d' as libc::c_char) as i32))
            && ((((*this)._M_spec.type_ as i32) == (('s' as libc::c_char) as i32))
                || (((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32)))
            && (((*this)._M_spec.sign != 0)
                || ((*this)._M_spec.alternate)
                || ((*this)._M_spec.zero))
        {
            __throw_format_error_166(
                if (('s' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                    c"format error: format-spec contains invalid formatting options for \'bool\'"
                        .as_ptr()
                } else {
                    c"format error: format-spec contains invalid formatting options for \'charT\'"
                        .as_ptr()
                },
            );
        }
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_182(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
    pub unsafe fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, (   &raw mut c as *mut libc::c_char   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<libc::c_char>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_166(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = value as libc::c_char;
            return std___format___integer_formatter_char___s__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative {   - ( c as i32 ) as libc::c_char   } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_169(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_170(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }
    pub unsafe fn _M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0_u32);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___s__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___s__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_char___s__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_char___c__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___c__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___integer_formatter_char___c__;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            (*if (('c' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                c"bBdoxXs".as_ptr().cast::<[libc::c_char; 8]>()
            } else {
                c"bBcdoxX".as_ptr().cast::<[libc::c_char; 8]>()
            })
            .as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        if ((*this)._M_spec.type_ as i32) == (0) {
            (*this)._M_spec.type_ = 'c' as libc::c_char;
        }
        if ((('c' as libc::c_char) as i32) != (('d' as libc::c_char) as i32))
            && ((((*this)._M_spec.type_ as i32) == (('c' as libc::c_char) as i32))
                || (((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32)))
            && (((*this)._M_spec.sign != 0)
                || ((*this)._M_spec.alternate)
                || ((*this)._M_spec.zero))
        {
            __throw_format_error_166(
                if (('c' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                    c"format error: format-spec contains invalid formatting options for \'bool\'"
                        .as_ptr()
                } else {
                    c"format error: format-spec contains invalid formatting options for \'charT\'"
                        .as_ptr()
                },
            );
        }
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_182(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
    pub unsafe fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___c__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, (   &raw mut c as *mut libc::c_char   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<libc::c_char>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_166(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = value as libc::c_char;
            return std___format___integer_formatter_char___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative {   - ( c as i32 ) as libc::c_char   } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_169(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_170(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }
    pub unsafe fn _M_format_value_5_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value as i32) < (0);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___c__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___c__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_char___c__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_char___d__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___d__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___integer_formatter_char___d__;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            (*if (('d' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                c"bBdoxXs".as_ptr().cast::<[libc::c_char; 8]>()
            } else {
                c"bBcdoxX".as_ptr().cast::<[libc::c_char; 8]>()
            })
            .as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        if ((*this)._M_spec.type_ as i32) == (0) {
            (*this)._M_spec.type_ = 'd' as libc::c_char;
        }
        {}
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_182(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
    pub unsafe fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___d__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, (   &raw mut c as *mut libc::c_char   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<libc::c_char>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_166(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = value as libc::c_char;
            return std___format___integer_formatter_char___d__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative {   - ( c as i32 ) as libc::c_char   } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_169(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_170(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }
    pub unsafe fn _M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0_i128);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
    pub unsafe fn _M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0_u128);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___d__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_char___d__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___float_formatter_char_ {
    _M_spec: std___format___spec,
}
impl std___format___float_formatter_char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___float_formatter_char_;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::precision(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            c"aAeEfFgG".as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    unsafe fn _M_type(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        return if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            ((((*this)._M_spec.type_ as i32) - (('A' as libc::c_char) as i32))
                + (('a' as libc::c_char) as i32)) as libc::c_char
        } else {
            (*this)._M_spec.type_
        };
    }
    unsafe fn _M_complete(
        this: LvalueRef<Const<Self>>,
        text: LvalueRef<Vec<libc::c_char>>,
        mut prefix: usize,
        mut precision: usize,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let text = text.as_ptr() as *mut Vec<libc::c_char>;
        let mut exponent: usize = {
            let mut __tmp_142 = {
                if (std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
                    == (('a' as libc::c_char) as i32)
                {
                    'p' as libc::c_char
                } else {
                    'e' as libc::c_char
                }
            };
            (*text).find_chars(&[__tmp_142], 0_usize)
        };
        if (exponent) == (usize::MAX) {
            exponent = {
                let mut __tmp_143 = {
                    if (std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
                        == (('a' as libc::c_char) as i32)
                    {
                        'P' as libc::c_char
                    } else {
                        'E' as libc::c_char
                    }
                };
                (*text).find_chars(&[__tmp_143], 0_usize)
            };
        }
        if (exponent) == (usize::MAX) {
            exponent = (*text).len() - 1;
        }
        let mut digits: usize = 0_usize;
        let mut significant: bool = false;
        let mut point: bool = false;
        {
            let mut i: usize = prefix;
            'loop_: while (i) < (exponent) {
                'for_body: {
                    if ((&mut (*text))[i] as i32) == (('.' as libc::c_char) as i32) {
                        point = true;
                    } else {
                        significant = (significant)
                            || (((&mut (*text))[i] as i32) != (('0' as libc::c_char) as i32));
                        digits = (digits).wrapping_add(significant as usize);
                    }
                }
                i.prefix_inc();
            }
        }
        if !(significant) {
            digits = 1_usize;
        }
        let mut added: Vec<libc::c_char> = vec![0];
        let _dtor_added = DestroyGuard::new(&raw mut added);
        if !(point) {
            {
                (added).pop();
                (added).push('.' as libc::c_char);
                (added).push(0)
            };
        }
        if (std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
            == (('g' as libc::c_char) as i32)
        {
            'loop_: while (digits) < (precision) {
                'for_body: {
                    {
                        (added).pop();
                        (added).push('0' as libc::c_char);
                        (added).push(0)
                    };
                }
                digits.prefix_inc();
            }
        }
        {
            (*text).insert_chars(exponent, (added).chars());
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, Vec<libc::c_char>, |text| {
            std___format___float_formatter_char_::_M_convert_4_float(
                LvalueRef::bind(this),
                text,
                value,
                precision as i32,
            )
        });
        if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            {
                let mut __begin4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr());
                let mut __end4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr().add((text).len() - 1));
                'loop_: for _ in Iterator::new(
                    (&mut __begin4).bind_lvalue(),
                    (&mut __end4).bind_lvalue_const(),
                ) {
                    let c: *mut libc::c_char =
                        &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                            .as_ptr() as *mut libc::c_char));
                    if (((*c) as i32) >= (('a' as libc::c_char) as i32))
                        && (((*c) as i32) <= (('z' as libc::c_char) as i32))
                    {
                        (*c) = ((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char;
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_144: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_144,
                            Constructor::construct(
                                &raw mut __tmp_144,
                                ((&mut (RandomAccessIterator::Vec((text).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_185(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_144),
                            (*this)._M_spec.sign,
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((text).len() <= 1))
            && (((text[0_usize] as i32) == (('-' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == (('+' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == ((' ' as libc::c_char) as i32))))
            as usize;
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_170(
            basic_string_convert_168(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
    pub unsafe fn _M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, Vec<libc::c_char>, |text| {
            std___format___float_formatter_char_::_M_convert_4_double(
                LvalueRef::bind(this),
                text,
                value,
                precision as i32,
            )
        });
        if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            {
                let mut __begin4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr());
                let mut __end4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr().add((text).len() - 1));
                'loop_: for _ in Iterator::new(
                    (&mut __begin4).bind_lvalue(),
                    (&mut __end4).bind_lvalue_const(),
                ) {
                    let c: *mut libc::c_char =
                        &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                            .as_ptr() as *mut libc::c_char));
                    if (((*c) as i32) >= (('a' as libc::c_char) as i32))
                        && (((*c) as i32) <= (('z' as libc::c_char) as i32))
                    {
                        (*c) = ((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char;
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_145: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_145,
                            Constructor::construct(
                                &raw mut __tmp_145,
                                ((&mut (RandomAccessIterator::Vec((text).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_185(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_145),
                            (*this)._M_spec.sign,
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((text).len() <= 1))
            && (((text[0_usize] as i32) == (('-' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == (('+' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == ((' ' as libc::c_char) as i32))))
            as usize;
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_170(
            basic_string_convert_168(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
    pub unsafe fn _M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, Vec<libc::c_char>, |text| {
            std___format___float_formatter_char_::_M_convert_4_long_double(
                LvalueRef::bind(this),
                text,
                value,
                precision as i32,
            )
        });
        if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            {
                let mut __begin4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr());
                let mut __end4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr().add((text).len() - 1));
                'loop_: for _ in Iterator::new(
                    (&mut __begin4).bind_lvalue(),
                    (&mut __end4).bind_lvalue_const(),
                ) {
                    let c: *mut libc::c_char =
                        &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                            .as_ptr() as *mut libc::c_char));
                    if (((*c) as i32) >= (('a' as libc::c_char) as i32))
                        && (((*c) as i32) <= (('z' as libc::c_char) as i32))
                    {
                        (*c) = ((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char;
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_146: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_146,
                            Constructor::construct(
                                &raw mut __tmp_146,
                                ((&mut (RandomAccessIterator::Vec((text).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_185(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_146),
                            (*this)._M_spec.sign,
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((text).len() <= 1))
            && (((text[0_usize] as i32) == (('-' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == (('+' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == ((' ' as libc::c_char) as i32))))
            as usize;
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_170(
            basic_string_convert_168(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
    unsafe fn _M_convert_4_float(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut value: f32,
        mut precision: i32,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if (type_ as i32) == (('a' as libc::c_char) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as libc::c_char) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as libc::c_char) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    {
                        (text).pop();
                        (text).resize((size) as usize, 0);
                        (text).push(0)
                    };
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_152(begin, end, value, format, precision)
                    } else {
                        if (type_ as i32) == (('a' as libc::c_char) as i32) {
                            to_chars_151(begin, end, value, format)
                        } else {
                            to_chars_150(begin, end, value)
                        }
                    };
                    if (result.ec) == (0_i32) {
                        {
                            (text).pop();
                            (text).resize(
                                ((((result.ptr as usize)
                                    .wrapping_sub(begin as usize)
                                    .cast_signed()
                                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                    as i64) as usize) as usize,
                                0,
                            );
                            (text).push(0)
                        };
                        __return.write(std::mem::replace(&mut text, vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _M_convert_4_double(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if (type_ as i32) == (('a' as libc::c_char) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as libc::c_char) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as libc::c_char) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    {
                        (text).pop();
                        (text).resize((size) as usize, 0);
                        (text).push(0)
                    };
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_155(begin, end, value, format, precision)
                    } else {
                        if (type_ as i32) == (('a' as libc::c_char) as i32) {
                            to_chars_154(begin, end, value, format)
                        } else {
                            to_chars_153(begin, end, value)
                        }
                    };
                    if (result.ec) == (0_i32) {
                        {
                            (text).pop();
                            (text).resize(
                                ((((result.ptr as usize)
                                    .wrapping_sub(begin as usize)
                                    .cast_signed()
                                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                    as i64) as usize) as usize,
                                0,
                            );
                            (text).push(0)
                        };
                        __return.write(std::mem::replace(&mut text, vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _M_convert_4_long_double(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if (type_ as i32) == (('a' as libc::c_char) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as libc::c_char) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as libc::c_char) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    {
                        (text).pop();
                        (text).resize((size) as usize, 0);
                        (text).push(0)
                    };
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_158(begin, end, value, format, precision)
                    } else {
                        if (type_ as i32) == (('a' as libc::c_char) as i32) {
                            to_chars_157(begin, end, value, format)
                        } else {
                            to_chars_156(begin, end, value)
                        }
                    };
                    if (result.ec) == (0_i32) {
                        {
                            (text).pop();
                            (text).resize(
                                ((((result.ptr as usize)
                                    .wrapping_sub(begin as usize)
                                    .cast_signed()
                                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                    as i64) as usize) as usize,
                                0,
                            );
                            (text).push(0)
                        };
                        __return.write(std::mem::replace(&mut text, vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std___format___float_formatter_char_ {
    fn default() -> Self {
        unsafe {
            std___format___float_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub type std___format___kind = i32;
pub const std___format___kind_none: std___format___kind = 0;
pub const std___format___kind_boolean: std___format___kind = 1;
pub const std___format___kind_character: std___format___kind = 2;
pub const std___format___kind_integer: std___format___kind = 3;
pub const std___format___kind_unsigned_integer: std___format___kind = 4;
pub const std___format___kind_long_integer: std___format___kind = 5;
pub const std___format___kind_unsigned_long_integer: std___format___kind = 6;
pub const std___format___kind_widest_integer: std___format___kind = 7;
pub const std___format___kind_unsigned_widest_integer: std___format___kind = 8;
pub const std___format___kind_single: std___format___kind = 9;
pub const std___format___kind_real: std___format___kind = 10;
pub const std___format___kind_long_real: std___format___kind = 11;
pub const std___format___kind_c_string: std___format___kind = 12;
pub const std___format___kind_string: std___format___kind = 13;
pub const std___format___kind_pointer: std___format___kind = 14;
pub const std___format___kind_handle: std___format___kind = 15;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 2] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 2] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 1] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 1] , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }pub unsafe fn make_format_args_186 ( args_0: LvalueRef<i64 >, args_1: LvalueRef<i64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_ptr() as *mut i64;
    let args_1 = args_1.as_ptr() as *mut i64;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_long ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_long ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_187 ( args: LvalueRef<i64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *mut i64;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_long ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_188 ( args: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *mut i32;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_189 ( args: LvalueRef<u32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *mut u32;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_unsigned_int ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_190 ( args_0: LvalueRef<*const libc::c_char >, args_1: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_ptr() as *mut *const libc::c_char;
    let args_1 = args_1.as_ptr() as *mut i32;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_char_ptr ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_191 ( args_0: LvalueRef<i64 >, args_1: LvalueRef<Const<u32 >>, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_ptr() as *mut i64;
    let args_1 = args_1.as_ptr() as *const u32;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_long ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_unsigned_int ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___runtime_string_char_ {
    pub _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std___format___runtime_string_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___format___runtime_string_char_ {
    fn default() -> Self {
        unsafe {
            std___format___runtime_string_char_ {
                _M_text: <std_basic_string_view_char__std_char_traits_char__>::default(),
            }
        }
    }
}
pub unsafe fn __format_to_192(
    out: LvalueRef<Vec<libc::c_char>>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
    mut loc: *const libc::c_char,
) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    object!(
        parse,
        std_basic_format_parse_context_char_::constructor_1(format, 0_usize)
    );
    object!(context, std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::constructor_1(args , back_inserter_124 ( LvalueRef ::bind ( out ) , ) , loc ));
    'loop_: while (std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
        != (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse)))
    {
        let mut it: *const libc::c_char =
            std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse));
        let mut c: libc::c_char = *it;
        if ((c as i32) != (('{' as libc::c_char) as i32))
            && ((c as i32) != (('}' as libc::c_char) as i32))
        {
            {
                let mut __tmp_147 = { c };
                (*out).pop();
                (*out).push(__tmp_147);
                (*out).push(0)
            };
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(&raw mut parse),
                it.offset((1) as isize),
            );
            continue 'loop_;
        }
        it.prefix_inc();
        if ((it) != (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
            && (((*it) as i32) == (c as i32))
        {
            {
                let mut __tmp_148 = { c };
                (*out).pop();
                (*out).push(__tmp_148);
                (*out).push(0)
            };
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(&raw mut parse),
                it.offset((1) as isize),
            );
            continue 'loop_;
        }
        if (c as i32) == (('}' as libc::c_char) as i32) {
            __throw_format_error_166(c"format error: unmatched \'}\' in format string".as_ptr());
        }
        if {
            temporary!(__tmp_149: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
            (std_basic_string_view_char__std_char_traits_char__::find_45(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_149,
                        std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                            &raw mut __tmp_149,
                            it,
                            std_basic_format_parse_context_char_::end(LvalueRef::bind(
                                &raw const parse
                            ),)
                        )
                    ))),
                ),
                '}' as libc::c_char,
                0_usize,
            )) == (18446744073709551615 as usize)
        } {
            __unmatched_left_brace_172();
        }
        let mut id: usize = 0_usize;
        if (((*it) as i32) == (('}' as libc::c_char) as i32))
            || (((*it) as i32) == ((':' as libc::c_char) as i32))
        {
            id = std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(&raw mut parse));
        } else {
            std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(&raw mut parse), it);
            object!(
                parser,
                std___format___spec_parser_char_::constructor_1(LvalueRef::bind(&mut parse))
            );
            id = std___format___spec_parser_char_::arg_id(LvalueRef::bind(&raw mut parser));
            it = parser.first;
            if ((it)
                == (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
                || ((((*it) as i32) != (('}' as libc::c_char) as i32))
                    && (((*it) as i32) != ((':' as libc::c_char) as i32)))
            {
                __invalid_arg_id_171();
            }
        }
        if ((*it) as i32) == ((':' as libc::c_char) as i32) {
            it.prefix_inc();
        }
        std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(&raw mut parse), it);
        {
            temporary!(__tmp_150: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            {
                let __object = & ( * (temporary!(__tmp_150 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const context ) , id , ) ) ) ) ;
                let _context: *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  = & mut context ;
                std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_format ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut parse ) , LvalueRef ::bind ( _context ) , )
            }
        };
        if ((std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
            == (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
            || (((*std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
                as i32)
                != (('}' as libc::c_char) as i32))
        {
            __unmatched_left_brace_172();
        }
        ({
            let __object = &raw mut parse;
            let _it: *const libc::c_char =
                std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse))
                    .offset((1) as isize);
            std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(__object), _it)
        });
    }
}
impl std_basic_format_string_char__long_ref__long_ref_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 9]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__long_ref__long_ref_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__long_ref__long_ref_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_format_string_char__long_ref__long_ref_;
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__long_ref_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 6]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
impl std_basic_format_string_char__long_ref_ {
    pub unsafe fn constructor_1_2(this: *mut Self, text: *const [libc::c_char; 7]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__long_ref_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__long_ref_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_format_string_char__long_ref_;
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__int_ref_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 7]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__int_ref_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int_ref_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_format_string_char__int_ref_;
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__long_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 6]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
impl std_basic_format_string_char__long_ {
    pub unsafe fn constructor_1_2(this: *mut Self, text: *const [libc::c_char; 3]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__long_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__long_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_format_string_char__long_;
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__unsigned_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 6]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__unsigned_int_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__unsigned_int_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_format_string_char__unsigned_int_;
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__const_char_ptr__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 8]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__const_char_ptr__int_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__const_char_ptr__int_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_format_string_char__const_char_ptr__int_;
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__long__const_unsigned_int_ref_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 7]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__long__const_unsigned_int_ref_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__long__const_unsigned_int_ref_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this =
            this.as_ptr() as *const std_basic_format_string_char__long__const_unsigned_int_ref_;
        return (*this)._M_text;
    }
}
pub unsafe fn vformat_193(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let mut out: Vec<libc::c_char> = vec![0];
    let _dtor_out = DestroyGuard::new(&raw mut out);
    __format_to_192(LvalueRef::bind(&mut out), format, args, std::ptr::null());
    __return.write(std::mem::replace(&mut out, vec![0]));
    return;
}
pub unsafe fn format_194(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__long_ref__long_ref_,
    args_1: LvalueRef<i64>,
    args_2: LvalueRef<i64>,
) {
    let args_1 = args_1.as_ptr() as *mut i64;
    let args_2 = args_2.as_ptr() as *mut i64;
    {
        temporary!(__tmp_151: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_193(
            __return,
            std_basic_format_string_char__long_ref__long_ref_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_151 = make_format_args_186 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_195(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__long_ref_,
    args: LvalueRef<i64>,
) {
    let args = args.as_ptr() as *mut i64;
    {
        temporary!(__tmp_152: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_193(
            __return,
            std_basic_format_string_char__long_ref_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_152 = make_format_args_187 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_196(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__int_ref_,
    args: LvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    {
        temporary!(__tmp_153: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_193(
            __return,
            std_basic_format_string_char__int_ref_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_153 = make_format_args_188 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_197(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__long_,
    args: RvalueRef<i64>,
) {
    let args = args.as_ptr() as *mut i64;
    {
        temporary!(__tmp_154: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_193(
            __return,
            std_basic_format_string_char__long_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_154 = make_format_args_187 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_198(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__unsigned_int_,
    args: RvalueRef<u32>,
) {
    let args = args.as_ptr() as *mut u32;
    {
        temporary!(__tmp_155: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_193(
            __return,
            std_basic_format_string_char__unsigned_int_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_155 = make_format_args_189 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_199(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__const_char_ptr__int_,
    args_1: RvalueRef<*const libc::c_char>,
    args_2: RvalueRef<i32>,
) {
    let args_1 = args_1.as_ptr() as *mut *const libc::c_char;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        temporary!(__tmp_156: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_193(
            __return,
            std_basic_format_string_char__const_char_ptr__int_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_156 = make_format_args_190 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_200(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__long__const_unsigned_int_ref_,
    args_1: RvalueRef<i64>,
    args_2: LvalueRef<Const<u32>>,
) {
    let args_1 = args_1.as_ptr() as *mut i64;
    let args_2 = args_2.as_ptr() as *const u32;
    {
        temporary!(__tmp_157: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_193(
            __return,
            std_basic_format_string_char__long__const_unsigned_int_ref_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_157 = make_format_args_191 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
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
            temporary!(__tmp_159: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_158: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_158,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_158,
                        LvalueRef::bind(temporary!(__tmp_159 = 1))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_158),
                )
            })
            .as_ptr() as *mut std_chrono_day))
        });
    }
    pub unsafe fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_ptr() as *mut std_chrono_day;
        return LvalueRef::bind({
            temporary!(__tmp_161: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_160: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_160,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_160,
                        LvalueRef::bind(temporary!(__tmp_161 = 1))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_160),
                )
            })
            .as_ptr() as *mut std_chrono_day))
        });
    }
    pub unsafe fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_ptr() as *mut std_chrono_day;
        let mut old: std_chrono_day = *this;
        {
            temporary!(__tmp_163: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_162: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_162,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_162,
                        LvalueRef::bind(temporary!(__tmp_163 = 1))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_162),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_ptr() as *mut std_chrono_day;
        let mut old: std_chrono_day = *this;
        {
            temporary!(__tmp_165: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_164: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_164,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_164,
                        LvalueRef::bind(temporary!(__tmp_165 = 1))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_164),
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
            temporary!(__tmp_167: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_166: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_166,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_166,
                        LvalueRef::bind(temporary!(__tmp_167 = 1))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_166),
                )
            })
            .as_ptr() as *mut std_chrono_month))
        });
    }
    pub unsafe fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = this.as_ptr() as *mut std_chrono_month;
        return LvalueRef::bind({
            temporary!(__tmp_169: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_168: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_168,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_168,
                        LvalueRef::bind(temporary!(__tmp_169 = 1))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_168),
                )
            })
            .as_ptr() as *mut std_chrono_month))
        });
    }
    pub unsafe fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_ptr() as *mut std_chrono_month;
        let mut old: std_chrono_month = *this;
        {
            temporary!(__tmp_171: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_170: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_170,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_170,
                        LvalueRef::bind(temporary!(__tmp_171 = 1))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_170),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_ptr() as *mut std_chrono_month;
        let mut old: std_chrono_month = *this;
        {
            temporary!(__tmp_173: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_172: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_172,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_172,
                        LvalueRef::bind(temporary!(__tmp_173 = 1))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_172),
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
            temporary!(__tmp_175: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_174: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_174,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_174,
                        LvalueRef::bind(temporary!(__tmp_175 = 1))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_174),
                )
            })
            .as_ptr() as *mut std_chrono_year))
        });
    }
    pub unsafe fn operator_dec_11(this: LvalueRef<Self>) -> LvalueRef<std_chrono_year> {
        let this = this.as_ptr() as *mut std_chrono_year;
        return LvalueRef::bind({
            temporary!(__tmp_177: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_176: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_176,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_176,
                        LvalueRef::bind(temporary!(__tmp_177 = 1))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_176),
                )
            })
            .as_ptr() as *mut std_chrono_year))
        });
    }
    pub unsafe fn operator_post_inc_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_ptr() as *mut std_chrono_year;
        let mut old: std_chrono_year = *this;
        {
            temporary!(__tmp_179: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_178: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_178,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_178,
                        LvalueRef::bind(temporary!(__tmp_179 = 1))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_178),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_13(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_ptr() as *mut std_chrono_year;
        let mut old: std_chrono_year = *this;
        {
            temporary!(__tmp_181: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_180: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_180,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_180,
                        LvalueRef::bind(temporary!(__tmp_181 = 1))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_180),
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
pub unsafe fn operator_add_201(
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
        (&raw mut (*this).value_).write({ temporary!(__tmp_182: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());std_chrono_weekday::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_182 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) } );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
        (&raw mut (*this).value_).write({ temporary!(__tmp_183: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());std_chrono_weekday::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_183 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) } );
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
            temporary!(__tmp_185: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_184: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_184,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_184,
                        LvalueRef::bind(temporary!(__tmp_185 = 1))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_184),
                )
            })
            .as_ptr() as *mut std_chrono_weekday))
        });
    }
    pub unsafe fn operator_dec_10(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        return LvalueRef::bind({
            temporary!(__tmp_187: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_186: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_186,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_186,
                        LvalueRef::bind(temporary!(__tmp_187 = 1))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_186),
                )
            })
            .as_ptr() as *mut std_chrono_weekday))
        });
    }
    pub unsafe fn operator_post_inc_11(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        let mut old: std_chrono_weekday = *this;
        {
            temporary!(__tmp_189: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_188: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_188,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_188,
                        LvalueRef::bind(temporary!(__tmp_189 = 1))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_188),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        let mut old: std_chrono_weekday = *this;
        {
            temporary!(__tmp_191: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_190: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_190,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_190,
                        LvalueRef::bind(temporary!(__tmp_191 = 1))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_190),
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
            temporary!(__tmp_193: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_192: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_192,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                        &raw mut __tmp_192,
                        LvalueRef::bind(temporary!(
                            __tmp_193 = -((std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*n)),
                            )) % (7_i64))
                        ))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_192),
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
pub unsafe fn operator_sub_202(
    a: LvalueRef<Const<std_chrono_weekday>>,
    b: LvalueRef<Const<std_chrono_weekday>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.as_ptr() as *const std_chrono_weekday;
    let b = b.as_ptr() as *const std_chrono_weekday;
    return {
        temporary!(__tmp_194: u32 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_3(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_194 =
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_month_day {
    month_: std_chrono_month,
    day_: std_chrono_day,
}
impl std_chrono_month_day {
    pub unsafe fn constructor_2(
        this: *mut Self,
        m: LvalueRef<Const<std_chrono_month>>,
        d: LvalueRef<Const<std_chrono_day>>,
    ) {
        let m = m.as_ptr() as *const std_chrono_month;
        let d = d.as_ptr() as *const std_chrono_day;
        (&raw mut (*this).month_).write(*m);
        (&raw mut (*this).day_).write(*d);
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_month_day;
        return (*this).month_;
    }
    pub unsafe fn day(this: LvalueRef<Const<Self>>) -> std_chrono_day {
        let this = this.as_ptr() as *const std_chrono_month_day;
        return (*this).day_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_month_day;
        if (!(std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_))))
            || (!(std_chrono_day::ok(LvalueRef::bind(&raw const (*this).day_))))
        {
            return false;
        }
        let m: u32 = std_chrono_month::to_u32(LvalueRef::bind(&raw const (*this).month_));
        return (std_chrono_day::to_u32(LvalueRef::bind(&raw const (*this).day_)))
            <= (if (m) == (2_u32) {
                29_u32
            } else {
                if ((m) == (4_u32)) || ((m) == (6_u32)) || ((m) == (9_u32)) || ((m) == (11_u32)) {
                    30_u32
                } else {
                    31_u32
                }
            });
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_month_day>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_month_day;
        let _a0 = _a0.as_ptr() as *const std_chrono_month_day;
        return ({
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
        });
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month_day>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_chrono_month_day;
        let other = other.as_ptr() as *const std_chrono_month_day;
        return if !({
            let _other: *const std_chrono_month = &(*other).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        }) {
            {
                let _other: *const std_chrono_month = &(*other).month_;
                std_chrono_month::operator_cmp(
                    LvalueRef::bind(&raw const (*this).month_),
                    LvalueRef::bind(_other),
                )
            }
        } else {
            {
                let _other: *const std_chrono_day = &(*other).day_;
                std_chrono_day::operator_cmp(
                    LvalueRef::bind(&raw const (*this).day_),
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
pub unsafe fn operator_add_203(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: i64 = {
        temporary!(__tmp_195: std_chrono_month = ZeroInitialization::zero_init());
        ((std_chrono_month::to_u32(LvalueRef::bind(
            &(*(temporary!(
                __tmp_195 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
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
        temporary!(__tmp_197: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_196: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_198: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month = ZeroInitialization::zero_init();
            std_chrono_year_month::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_196,
                    std_chrono_year::constructor_2(
                        &raw mut __tmp_196,
                        ((std_chrono_year::to_i32(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_197 =
                                    std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                            )))
                        ),) as i64)
                            + (y)) as i32
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_198,
                    std_chrono_month::constructor_2(
                        &raw mut __tmp_198,
                        (((m) - ((y) * (12_i64))) + (1_i64)) as u32
                    )
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_204(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_200: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_199: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_201: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month = ZeroInitialization::zero_init();
            std_chrono_year_month::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_199 = {
                        temporary!(
                            __tmp_200 =
                                std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                        );
                        operator_add_201(LvalueRef::bind(&mut __tmp_200), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_201 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_205(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_203: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_202: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month = a;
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
            operator_add_203(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_202))
        }
    };
}
pub unsafe fn operator_sub_206(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_205: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_204: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month = a;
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
            operator_add_204(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_204))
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
            operator_add_203(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            operator_sub_205(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            operator_add_204(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            operator_sub_206(LvalueRef::bind(_a), LvalueRef::bind(n))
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
        this.write ( { temporary!(__tmp_207: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());temporary!(__tmp_206: std_chrono_year_month_day = ZeroInitialization::zero_init());  * (temporary!(__tmp_206 = std_chrono_year_month_day::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_207 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) ) )   } ) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
        this.write ( { temporary!(__tmp_209: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());temporary!(__tmp_208: std_chrono_year_month_day = ZeroInitialization::zero_init());  * (temporary!(__tmp_208 = std_chrono_year_month_day::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_209 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) ) )   } ) ;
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
            temporary!(__tmp_211: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_210: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_210, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(&raw mut __tmp_210, LvalueRef::bind(temporary!(__tmp_211 =   (   (   ( era ) * ( 146097_i64 )   ) + ( n )   ) - ( 719468_i64 )   ) )) ) )) ;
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
            temporary!(__tmp_213: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_212: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_212 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_213 = std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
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
            temporary!(__tmp_214: std_chrono_year = ZeroInitialization::zero_init());
            temporary!(__tmp_215: std_chrono_month = ZeroInitialization::zero_init());
            temporary!(__tmp_216: std_chrono_day = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
                std_chrono_year_month_day::constructor_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_214,
                        std_chrono_year::constructor_2(
                            &raw mut __tmp_214,
                            (((y) + ((era) * (400_i64)))
                                + ((if (m) >= (10_i64) { 1 } else { 0 }) as i64))
                                as i32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_215,
                        std_chrono_month::constructor_2(
                            &raw mut __tmp_215,
                            if (m) < (10_i64) {
                                (m) + (3_i64)
                            } else {
                                (m) - (9_i64)
                            } as u32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_216,
                        std_chrono_day::constructor_2(&raw mut __tmp_216, d as u32)
                    )),
                );
                __v
            }
        };
    }
}
pub unsafe fn operator_add_207(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month_day;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: std_chrono_year_month = {
        temporary!(__tmp_218: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_219: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_217: std_chrono_year_month = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_217,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_217,
                    LvalueRef::bind(temporary!(
                        __tmp_218 =
                            std_chrono_year_month_day::year(LvalueRef::bind(&raw const (*a)),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_219 =
                            std_chrono_year_month_day::month(LvalueRef::bind(&raw const (*a)),)
                    ))
                )
            );
            operator_add_203(LvalueRef::bind(&mut __tmp_217), LvalueRef::bind(n))
        }
    };
    return {
        temporary!(__tmp_220: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_221: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_222: std_chrono_day = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_220 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_221 = std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_222 = std_chrono_year_month_day::day(LvalueRef::bind(&raw const (*a)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_208(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month_day;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_224: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_223: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_225: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_226: std_chrono_day = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_223 = {
                        temporary!(
                            __tmp_224 =
                                std_chrono_year_month_day::year(LvalueRef::bind(&raw const (*a)),)
                        );
                        operator_add_201(LvalueRef::bind(&mut __tmp_224), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_225 = std_chrono_year_month_day::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_226 = std_chrono_year_month_day::day(LvalueRef::bind(&raw const (*a)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_209(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month_day;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_228: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_227: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_day = a;
            temporary!(
                __tmp_227,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_227,
                    LvalueRef::bind(temporary!(
                        __tmp_228 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_207(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_227))
        }
    };
}
pub unsafe fn operator_sub_210(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month_day;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_230: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_229: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_day = a;
            temporary!(
                __tmp_229,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_229,
                    LvalueRef::bind(temporary!(
                        __tmp_230 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_208(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_229))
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
            operator_add_207(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            operator_sub_209(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            operator_add_208(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            operator_sub_210(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            temporary!(__tmp_231: std_chrono_month = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_day = ZeroInitialization::zero_init();
                std_chrono_day::constructor_2(&raw mut __v, {
                    let _y: *const std_chrono_year = &(*this).year_;
                    temporary!(
                        __tmp_231 = std_chrono_month_day_last::month(LvalueRef::bind(
                            &raw const (*this).last_
                        ),)
                    );
                    std_chrono_year_month_day::__last(
                        LvalueRef::bind(_y),
                        LvalueRef::bind(&mut __tmp_231),
                    )
                });
                __v
            }
        };
    }    pub unsafe fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return {
            temporary!(__tmp_233: std_chrono_month = ZeroInitialization::zero_init());
            temporary!(__tmp_234: std_chrono_day = ZeroInitialization::zero_init());
            temporary!(__tmp_232: std_chrono_year_month_day = ZeroInitialization::zero_init());
            std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_232, std_chrono_year_month_day::constructor_2(&raw mut __tmp_232, LvalueRef::bind(& ( * this ) . year_ ), LvalueRef::bind(temporary!(__tmp_233 = std_chrono_month_day_last::month ( LvalueRef::bind(&raw const ( * this ) . last_ ) , ) ) ), LvalueRef::bind(temporary!(__tmp_234 = std_chrono_year_month_day_last::day ( LvalueRef::bind(this ) , ) ) )) ) ) ) ) , )
        };
    }
    pub unsafe fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____11(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return {
            temporary!(__tmp_236: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_235: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_235 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_236 = std_chrono_year_month_day_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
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
            temporary!(__tmp_237: std_chrono_year_month_day = ZeroInitialization::zero_init());
            temporary!(__tmp_238: std_chrono_weekday = ZeroInitialization::zero_init());
            std_chrono_year_month_weekday::constructor_5(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_237,
                    std_chrono_year_month_day::constructor_3(
                        &raw mut __tmp_237,
                        LvalueRef::bind(date)
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_238,
                    std_chrono_weekday::constructor_3(&raw mut __tmp_238, LvalueRef::bind(date))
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
            temporary!(__tmp_239: std_chrono_year_month_day = ZeroInitialization::zero_init());
            temporary!(__tmp_240: std_chrono_weekday = ZeroInitialization::zero_init());
            std_chrono_year_month_weekday::constructor_5(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_239,
                    std_chrono_year_month_day::constructor_4(
                        &raw mut __tmp_239,
                        LvalueRef::bind(date)
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_240,
                    std_chrono_weekday::constructor_4(&raw mut __tmp_240, LvalueRef::bind(date))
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
        let first : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_242: std_chrono_day = ZeroInitialization::zero_init());temporary!(__tmp_241: std_chrono_year_month_day = ZeroInitialization::zero_init());std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_241, std_chrono_year_month_day::constructor_2(&raw mut __tmp_241, LvalueRef::bind(& ( * this ) . year_ ), LvalueRef::bind(& ( * this ) . month_ ), LvalueRef::bind(temporary!(__tmp_242, std_chrono_day::constructor_2(&raw mut __tmp_242, 1_u32 ) ) )) ) ) ) ) , ) } ;
        return {
            temporary!(__tmp_245: std_chrono_weekday = ZeroInitialization::zero_init());
            temporary!(__tmp_246: std_chrono_weekday = ZeroInitialization::zero_init());
            temporary!(__tmp_244: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_243: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_248: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_247: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_243 = {
                        let _t: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & first ;
                        temporary!(
                            __tmp_244 = {
                                temporary!(
                                    __tmp_245 = std_chrono_year_month_weekday::weekday(
                                        LvalueRef::bind(this),
                                    )
                                );
                                temporary!(
                                    __tmp_246,
                                    std_chrono_weekday::constructor_3(
                                        &raw mut __tmp_246,
                                        LvalueRef::bind(&first)
                                    )
                                );
                                operator_sub_202(
                                    LvalueRef::bind(&mut __tmp_245),
                                    LvalueRef::bind(&mut __tmp_246),
                                )
                            }
                        );
                        operator_add_116(LvalueRef::bind(_t), LvalueRef::bind(&mut __tmp_244))
                    }
                );
                temporary!(
                    __tmp_247,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_247,
                        LvalueRef::bind(temporary!(
                            __tmp_248 =
                                ((std_chrono_year_month_weekday::index(LvalueRef::bind(this),)
                                    as i32)
                                    - (1))
                                    * (7)
                        ))
                    )
                );
                operator_add_116(
                    LvalueRef::bind(&mut __tmp_243),
                    LvalueRef::bind(&mut __tmp_247),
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
            temporary!(__tmp_250: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_249: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_249 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_250 = std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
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
            temporary!(__tmp_253: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_252: std_chrono_year_month_day = ZeroInitialization::zero_init());
            temporary!(__tmp_251: std_chrono_month = ZeroInitialization::zero_init());
            ((std_chrono_year_month_weekday::index(LvalueRef::bind(this))) < (5_u32))
                || ({
                    let __object = & ( * (temporary!(__tmp_251 = std_chrono_year_month_day::month ( LvalueRef::bind(& ( * (temporary!(__tmp_252, std_chrono_year_month_day::constructor_3(&raw mut __tmp_252, LvalueRef::bind(temporary!(__tmp_253 = std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) )) ) ) ) ) , ) ) ) ) ;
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
            temporary!(__tmp_254: std_chrono_day = ZeroInitialization::zero_init());
            std_chrono_weekday_indexed::constructor_2(
                &raw mut (*this).weekday_,
                LvalueRef::bind(day),
                (((std_chrono_day::to_u32(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_254 =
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
pub unsafe fn operator_add_211(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.as_ptr() as *const std_chrono_year_month_day_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: std_chrono_year_month = {
        temporary!(__tmp_256: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_257: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_255: std_chrono_year_month = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_255,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_255,
                    LvalueRef::bind(temporary!(
                        __tmp_256 =
                            std_chrono_year_month_day_last::year(LvalueRef::bind(&raw const (*a)),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_257 = std_chrono_year_month_day_last::month(LvalueRef::bind(
                            &raw const (*a)
                        ),)
                    ))
                )
            );
            operator_add_203(LvalueRef::bind(&mut __tmp_255), LvalueRef::bind(n))
        }
    };
    return {
        temporary!(__tmp_258: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_260: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_259: std_chrono_month_day_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day_last = ZeroInitialization::zero_init();
            std_chrono_year_month_day_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_258 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_259,
                    std_chrono_month_day_last::constructor_1(
                        &raw mut __tmp_259,
                        LvalueRef::bind(temporary!(
                            __tmp_260 =
                                std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                        ))
                    )
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_212(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.as_ptr() as *const std_chrono_year_month_day_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_262: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_261: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_264: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_263: std_chrono_month_day_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day_last = ZeroInitialization::zero_init();
            std_chrono_year_month_day_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_261 = {
                        temporary!(
                            __tmp_262 = std_chrono_year_month_day_last::year(LvalueRef::bind(
                                &raw const (*a)
                            ),)
                        );
                        operator_add_201(LvalueRef::bind(&mut __tmp_262), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_263,
                    std_chrono_month_day_last::constructor_1(
                        &raw mut __tmp_263,
                        LvalueRef::bind(temporary!(
                            __tmp_264 = std_chrono_year_month_day_last::month(LvalueRef::bind(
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
pub unsafe fn operator_sub_213(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.as_ptr() as *const std_chrono_year_month_day_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_266: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_265: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_day_last = a;
            temporary!(
                __tmp_265,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_265,
                    LvalueRef::bind(temporary!(
                        __tmp_266 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_211(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_265))
        }
    };
}
pub unsafe fn operator_sub_214(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.as_ptr() as *const std_chrono_year_month_day_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_268: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_267: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_day_last = a;
            temporary!(
                __tmp_267,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_267,
                    LvalueRef::bind(temporary!(
                        __tmp_268 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_212(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_267))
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
            operator_add_211(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            operator_sub_213(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            operator_add_212(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            operator_sub_214(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_add_215(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: std_chrono_year_month = {
        temporary!(__tmp_270: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_271: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_269: std_chrono_year_month = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_269,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_269,
                    LvalueRef::bind(temporary!(
                        __tmp_270 =
                            std_chrono_year_month_weekday::year(LvalueRef::bind(&raw const (*a)),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_271 =
                            std_chrono_year_month_weekday::month(LvalueRef::bind(&raw const (*a)),)
                    ))
                )
            );
            operator_add_203(LvalueRef::bind(&mut __tmp_269), LvalueRef::bind(n))
        }
    };
    return {
        temporary!(__tmp_272: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_273: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_274: std_chrono_weekday_indexed = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_272 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_273 = std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_274 = std_chrono_year_month_weekday::weekday_indexed(LvalueRef::bind(
                        &raw const (*a)
                    ),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_216(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_276: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_275: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_277: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_278: std_chrono_weekday_indexed = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_275 = {
                        temporary!(
                            __tmp_276 = std_chrono_year_month_weekday::year(LvalueRef::bind(
                                &raw const (*a)
                            ),)
                        );
                        operator_add_201(LvalueRef::bind(&mut __tmp_276), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_277 =
                        std_chrono_year_month_weekday::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_278 = std_chrono_year_month_weekday::weekday_indexed(LvalueRef::bind(
                        &raw const (*a)
                    ),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_217(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_280: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_279: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_weekday = a;
            temporary!(
                __tmp_279,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_279,
                    LvalueRef::bind(temporary!(
                        __tmp_280 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_215(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_279))
        }
    };
}
pub unsafe fn operator_sub_218(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_282: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_281: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_weekday = a;
            temporary!(
                __tmp_281,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_281,
                    LvalueRef::bind(temporary!(
                        __tmp_282 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_216(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_281))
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
            operator_add_215(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            operator_sub_217(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            operator_add_216(LvalueRef::bind(_a), LvalueRef::bind(n))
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
            operator_sub_218(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_div_219(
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
pub unsafe fn operator_div_220(
    a: LvalueRef<Const<std_chrono_month>>,
    b: LvalueRef<Const<std_chrono_day>>,
) -> std_chrono_month_day {
    let a = a.as_ptr() as *const std_chrono_month;
    let b = b.as_ptr() as *const std_chrono_day;
    return {
        let mut __v: std_chrono_month_day = ZeroInitialization::zero_init();
        std_chrono_month_day::constructor_2(&raw mut __v, LvalueRef::bind(a), LvalueRef::bind(b));
        __v
    };
}
pub unsafe fn operator_div_221(
    a: LvalueRef<Const<std_chrono_year_month>>,
    mut b: i32,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month;
    return {
        temporary!(__tmp_283: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_284: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_285: std_chrono_day = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_283 = std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_284 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_285,
                    std_chrono_day::constructor_2(&raw mut __tmp_285, b as u32)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_div_222(
    a: LvalueRef<Const<std_chrono_year_month>>,
    b: LvalueRef<Const<std_chrono_weekday_indexed>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let b = b.as_ptr() as *const std_chrono_weekday_indexed;
    return {
        temporary!(__tmp_286: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_287: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_286 = std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_287 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(b),
            );
            __v
        }
    };
}
pub unsafe fn __fractional_width_223(mut den: i64) -> u32 {
    let mut twos: u32 = 0_u32;
    let mut fives: u32 = 0_u32;
    'loop_: while ((den) % (2_i64)) == (0_i64) {
        'for_body: {
            twos.prefix_inc();
        }
        den /= 2_i64;
    }
    'loop_: while ((den) % (5_i64)) == (0_i64) {
        'for_body: {
            fives.prefix_inc();
        }
        den /= 5_i64;
    }
    let width: u32 = if (twos) > (fives) { twos } else { fives };
    return if (den) != (1_i64) {
        6_u32
    } else {
        if (width) > (18_u32) { 18_u32 } else { width }
    };
}
pub unsafe fn __pow10_224(mut n: u32) -> i64 {
    let mut value: i64 = 1_i64;
    'loop_: while (n) != (0_u32) {
        'for_body: {
            value *= 10_i64;
        }
        n.prefix_dec();
    }
    return value;
}
pub static mut fractional_width_225: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { __fractional_width_223(1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___ {
    negative_: bool,
    hours_: std_chrono_duration_long__std_ratio_3600__1__,
    minutes_: std_chrono_duration_long__std_ratio_60__1__,
    seconds_: std_chrono_duration_long__std_ratio_1__1__,
    subseconds_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut d: std_chrono_duration_long__std_ratio_1__1__,
    ) {
        (&raw mut (*this).negative_).write({ temporary!(__tmp_288: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());libcc2rs::is_lt(   { let _a: *const std_chrono_duration_long__std_ratio_1__1__  = & d ; temporary!(__tmp_288 = std_chrono_duration_long__std_ratio_1__1__::zero ( ) ); operator_cmp_103 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_288 ) , ) }    ) } );
        (&raw mut (*this).hours_).write({ temporary!(__tmp_289: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());  { temporary!(__tmp_289 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::__abs ( d , ) ); duration_cast_79 ( LvalueRef ::bind ( & mut __tmp_289 ) , ) }   } );
        (&raw mut (*this).minutes_).write({ temporary!(__tmp_291: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());temporary!(__tmp_290: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());  { temporary!(__tmp_290 =   { temporary!(__tmp_291 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::__abs ( d , ) ); operator_sub_95 ( LvalueRef ::bind ( & mut __tmp_291 ) , LvalueRef ::bind ( & ( * this ) . hours_ ) , ) }   ); duration_cast_78 ( LvalueRef ::bind ( & mut __tmp_290 ) , ) }   } );
        (&raw mut (*this).seconds_).write({ temporary!(__tmp_294: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());temporary!(__tmp_293: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());temporary!(__tmp_292: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());  { temporary!(__tmp_292 =   { temporary!(__tmp_293 =   { temporary!(__tmp_294 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::__abs ( d , ) ); operator_sub_95 ( LvalueRef ::bind ( & mut __tmp_294 ) , LvalueRef ::bind ( & ( * this ) . hours_ ) , ) }   ); let _b: *const std_chrono_duration_long__std_ratio_60__1__  = & ( * this ) . minutes_ ; operator_sub_96 ( LvalueRef ::bind ( & mut __tmp_293 ) , LvalueRef ::bind ( _b ) , ) }   ); duration_cast_80 ( LvalueRef ::bind ( & mut __tmp_292 ) , ) }   } );
        (&raw mut (*this).subseconds_).write({ temporary!(__tmp_298: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());temporary!(__tmp_297: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());temporary!(__tmp_296: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());temporary!(__tmp_295: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());  { temporary!(__tmp_295 =   { temporary!(__tmp_296 =   { temporary!(__tmp_297 =   { temporary!(__tmp_298 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::__abs ( d , ) ); operator_sub_95 ( LvalueRef ::bind ( & mut __tmp_298 ) , LvalueRef ::bind ( & ( * this ) . hours_ ) , ) }   ); let _b: *const std_chrono_duration_long__std_ratio_60__1__  = & ( * this ) . minutes_ ; operator_sub_96 ( LvalueRef ::bind ( & mut __tmp_297 ) , LvalueRef ::bind ( _b ) , ) }   ); let _b: *const std_chrono_duration_long__std_ratio_1__1__  = & ( * this ) . seconds_ ; operator_sub_94 ( LvalueRef ::bind ( & mut __tmp_296 ) , LvalueRef ::bind ( _b ) , ) }   ); duration_cast_80 ( LvalueRef ::bind ( & mut __tmp_295 ) , ) }   } );
    }
    pub unsafe fn is_negative(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            this.as_ptr() as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___;
        return (*this).negative_;
    }
    pub unsafe fn hours(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_3600__1__ {
        let this =
            this.as_ptr() as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___;
        return (*this).hours_;
    }
    pub unsafe fn minutes(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_60__1__ {
        let this =
            this.as_ptr() as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___;
        return (*this).minutes_;
    }
    pub unsafe fn seconds(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1__ {
        let this =
            this.as_ptr() as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___;
        return (*this).seconds_;
    }
    unsafe fn __abs(
        mut d: std_chrono_duration_long__std_ratio_1__1__,
    ) -> std_chrono_duration_long__std_ratio_1__1__ {
        {
            return abs_111(d);
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut fractional_width_226: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { __fractional_width_223(1000 as i64) });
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
        (&raw mut (*this).negative_).write({ temporary!(__tmp_299: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());libcc2rs::is_lt(   { let _a: *const std_chrono_duration_long__std_ratio_1__1000__  = & d ; temporary!(__tmp_299 = std_chrono_duration_long__std_ratio_1__1000__::zero ( ) ); operator_cmp_106 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_299 ) , ) }    ) } );
        (&raw mut (*this).hours_).write({ temporary!(__tmp_300: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());  { temporary!(__tmp_300 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( d , ) ); duration_cast_83 ( LvalueRef ::bind ( & mut __tmp_300 ) , ) }   } );
        (&raw mut (*this).minutes_).write({ temporary!(__tmp_302: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());temporary!(__tmp_301: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());  { temporary!(__tmp_301 =   { temporary!(__tmp_302 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( d , ) ); operator_sub_99 ( LvalueRef ::bind ( & mut __tmp_302 ) , LvalueRef ::bind ( & ( * this ) . hours_ ) , ) }   ); duration_cast_84 ( LvalueRef ::bind ( & mut __tmp_301 ) , ) }   } );
        (&raw mut (*this).seconds_).write({ temporary!(__tmp_305: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());temporary!(__tmp_304: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());temporary!(__tmp_303: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());  { temporary!(__tmp_303 =   { temporary!(__tmp_304 =   { temporary!(__tmp_305 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( d , ) ); operator_sub_99 ( LvalueRef ::bind ( & mut __tmp_305 ) , LvalueRef ::bind ( & ( * this ) . hours_ ) , ) }   ); let _b: *const std_chrono_duration_long__std_ratio_60__1__  = & ( * this ) . minutes_ ; operator_sub_100 ( LvalueRef ::bind ( & mut __tmp_304 ) , LvalueRef ::bind ( _b ) , ) }   ); duration_cast_85 ( LvalueRef ::bind ( & mut __tmp_303 ) , ) }   } );
        (&raw mut (*this).subseconds_).write({ temporary!(__tmp_309: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());temporary!(__tmp_308: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());temporary!(__tmp_307: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());temporary!(__tmp_306: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());  { temporary!(__tmp_306 =   { temporary!(__tmp_307 =   { temporary!(__tmp_308 =   { temporary!(__tmp_309 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( d , ) ); operator_sub_99 ( LvalueRef ::bind ( & mut __tmp_309 ) , LvalueRef ::bind ( & ( * this ) . hours_ ) , ) }   ); let _b: *const std_chrono_duration_long__std_ratio_60__1__  = & ( * this ) . minutes_ ; operator_sub_100 ( LvalueRef ::bind ( & mut __tmp_308 ) , LvalueRef ::bind ( _b ) , ) }   ); let _b: *const std_chrono_duration_long__std_ratio_1__1__  = & ( * this ) . seconds_ ; operator_sub_101 ( LvalueRef ::bind ( & mut __tmp_307 ) , LvalueRef ::bind ( _b ) , ) }   ); duration_cast_81 ( LvalueRef ::bind ( & mut __tmp_306 ) , ) }   } );
    }
    pub unsafe fn is_negative(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___;
        return (*this).negative_;
    }
    pub unsafe fn hours(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_3600__1__ {
        let this = this.as_ptr()
            as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___;
        return (*this).hours_;
    }
    pub unsafe fn minutes(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_60__1__ {
        let this = this.as_ptr()
            as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___;
        return (*this).minutes_;
    }
    pub unsafe fn seconds(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1__ {
        let this = this.as_ptr()
            as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___;
        return (*this).seconds_;
    }
    pub unsafe fn subseconds(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1000__ {
        let this = this.as_ptr()
            as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___;
        return (*this).subseconds_;
    }
    unsafe fn __abs(
        mut d: std_chrono_duration_long__std_ratio_1__1000__,
    ) -> std_chrono_duration_long__std_ratio_1__1000__ {
        {
            return abs_112(d);
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut fractional_width_227: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { __fractional_width_223(1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_86400__1___ {
    negative_: bool,
    hours_: std_chrono_duration_long__std_ratio_3600__1__,
    minutes_: std_chrono_duration_long__std_ratio_60__1__,
    seconds_: std_chrono_duration_long__std_ratio_1__1__,
    subseconds_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_86400__1___ {}
pub static mut fractional_width_228: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { __fractional_width_223(1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_60__1___ {
    negative_: bool,
    hours_: std_chrono_duration_long__std_ratio_3600__1__,
    minutes_: std_chrono_duration_long__std_ratio_60__1__,
    seconds_: std_chrono_duration_long__std_ratio_1__1__,
    subseconds_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_60__1___ {}
pub static mut January_229: std::cell::LazyCell<std_chrono_month> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_chrono_month = ZeroInitialization::zero_init();
            std_chrono_month::constructor_2(&raw mut __v, 1_u32);
            __v
        }
    });
pub static mut Sunday_230: std::cell::LazyCell<std_chrono_weekday> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_chrono_weekday = ZeroInitialization::zero_init();
            std_chrono_weekday::constructor_2(&raw mut __v, 0_u32);
            __v
        }
    });
pub static mut Monday_231: std::cell::LazyCell<std_chrono_weekday> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_chrono_weekday = ZeroInitialization::zero_init();
            std_chrono_weekday::constructor_2(&raw mut __v, 1_u32);
            __v
        }
    });
pub static mut Thursday_232: std::cell::LazyCell<std_chrono_weekday> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_chrono_weekday = ZeroInitialization::zero_init();
            std_chrono_weekday::constructor_2(&raw mut __v, 4_u32);
            __v
        }
    });
pub static mut __chrono_month_233: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut __chrono_day_234: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 4 });
pub static mut __chrono_weekday_235: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut __chrono_duration_236: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 128 });
pub static mut __chrono_date_237: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 15 });
pub static mut __chrono_date_time_238: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 31 });
pub static mut __chrono_all_239: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 63 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___format___chrono_fields {
    pub parts: i32,
    pub is_negative: bool,
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub weekday: u32,
    pub days: i64,
    pub hours: i64,
    pub minutes: i64,
    pub seconds: i64,
    pub precise_seconds: Vec<libc::c_char>,
    pub count: Vec<libc::c_char>,
    pub unit: Vec<libc::c_char>,
    pub has_abbreviation: bool,
    pub abbreviation: Vec<libc::c_char>,
    pub has_offset: bool,
    pub offset: i64,
}
impl std___format___chrono_fields {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___format___chrono_fields>) {
        let _a0 = _a0.as_ptr() as *mut std___format___chrono_fields;
        (&raw mut (*this).parts).write((*_a0).parts);
        (&raw mut (*this).is_negative).write((*_a0).is_negative);
        (&raw mut (*this).year).write((*_a0).year);
        (&raw mut (*this).month).write((*_a0).month);
        (&raw mut (*this).day).write((*_a0).day);
        (&raw mut (*this).weekday).write((*_a0).weekday);
        (&raw mut (*this).days).write((*_a0).days);
        (&raw mut (*this).hours).write((*_a0).hours);
        (&raw mut (*this).minutes).write((*_a0).minutes);
        (&raw mut (*this).seconds).write((*_a0).seconds);
        (&raw mut (*this).precise_seconds)
            .write(std::mem::replace(&mut (*_a0).precise_seconds, vec![0]));
        (&raw mut (*this).count).write(std::mem::replace(&mut (*_a0).count, vec![0]));
        (&raw mut (*this).unit).write(std::mem::replace(&mut (*_a0).unit, vec![0]));
        (&raw mut (*this).has_abbreviation).write((*_a0).has_abbreviation);
        (&raw mut (*this).abbreviation).write(std::mem::replace(&mut (*_a0).abbreviation, vec![0]));
        (&raw mut (*this).has_offset).write((*_a0).has_offset);
        (&raw mut (*this).offset).write((*_a0).offset);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).parts).write(0);
        (&raw mut (*this).is_negative).write(false);
        (&raw mut (*this).year).write(0);
        (&raw mut (*this).month).write(0_u32);
        (&raw mut (*this).day).write(0_u32);
        (&raw mut (*this).weekday).write(0_u32);
        (&raw mut (*this).days).write(0_i64);
        (&raw mut (*this).hours).write(0_i64);
        (&raw mut (*this).minutes).write(0_i64);
        (&raw mut (*this).seconds).write(0_i64);
        (&raw mut (*this).precise_seconds).write(vec![0]);
        (&raw mut (*this).count).write(vec![0]);
        (&raw mut (*this).unit).write(vec![0]);
        (&raw mut (*this).has_abbreviation).write(false);
        (&raw mut (*this).abbreviation).write(vec![0]);
        (&raw mut (*this).has_offset).write(false);
        (&raw mut (*this).offset).write(0_i64);
    }
}
pub unsafe fn __two_digits_240(__return: *mut Vec<libc::c_char>, mut n: i64) {
    let mut text: Vec<libc::c_char> = vec!['9' as libc::c_char; (2_usize) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    if ((n) >= (0_i64)) && ((n) <= (99_i64)) {
        text[0_usize] = ((('0' as libc::c_char) as i64) + ((n) / (10_i64))) as libc::c_char;
        text[1_usize] = ((('0' as libc::c_char) as i64) + ((n) % (10_i64))) as libc::c_char;
    }
    __return.write(std::mem::replace(&mut text, vec![0]));
    return;
}
pub unsafe fn __set_date_241(
    fields: LvalueRef<std___format___chrono_fields>,
    date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
) {
    let fields = fields.as_ptr() as *mut std___format___chrono_fields;
    let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    object!(
        ymd,
        std_chrono_year_month_day::constructor_3(LvalueRef::bind(date))
    );
    {
        temporary!(__tmp_310: std_chrono_year = ZeroInitialization::zero_init());
        (*fields).year = std_chrono_year::to_i32(LvalueRef::bind(
            &(*(temporary!(
                __tmp_310 = std_chrono_year_month_day::year(LvalueRef::bind(&raw const ymd),)
            ))),
        ))
    };
    {
        temporary!(__tmp_311: std_chrono_month = ZeroInitialization::zero_init());
        (*fields).month = std_chrono_month::to_u32(LvalueRef::bind(
            &(*(temporary!(
                __tmp_311 = std_chrono_year_month_day::month(LvalueRef::bind(&raw const ymd),)
            ))),
        ))
    };
    {
        temporary!(__tmp_312: std_chrono_day = ZeroInitialization::zero_init());
        (*fields).day = std_chrono_day::to_u32(LvalueRef::bind(
            &(*(temporary!(
                __tmp_312 = std_chrono_year_month_day::day(LvalueRef::bind(&raw const ymd),)
            ))),
        ))
    };
    {
        temporary!(__tmp_313: std_chrono_weekday = ZeroInitialization::zero_init());
        (*fields).weekday = std_chrono_weekday::c_encoding(LvalueRef::bind(
            &(*(temporary!(
                __tmp_313,
                std_chrono_weekday::constructor_3(&raw mut __tmp_313, LvalueRef::bind(date))
            ))),
        ))
    };
    {
        temporary!(__tmp_314: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        ( * fields ) . days = std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_314 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , )
    };
}
pub unsafe fn __set_time_242(
    fields: LvalueRef<std___format___chrono_fields>,
    time: LvalueRef<Const<std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___>>,
) {
    let fields = fields.as_ptr() as *mut std___format___chrono_fields;
    let time =
        time.as_ptr() as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___;
    let width: u32 = 0 as u32;
    (*fields).is_negative =
        std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::is_negative(
            LvalueRef::bind(&raw const (*time)),
        );
    {
        temporary!(__tmp_315: std_chrono_duration_long__std_ratio_3600__1__ = ZeroInitialization::zero_init());
        (*fields).hours = std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
            &(*(temporary!(
                __tmp_315 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::hours(
                    LvalueRef::bind(&raw const (*time)),
                )
            ))),
        ))
    };
    {
        temporary!(__tmp_316: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        (*fields).minutes = std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
            &(*(temporary!(
                __tmp_316 =
                    std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::minutes(
                        LvalueRef::bind(&raw const (*time)),
                    )
            ))),
        ))
    };
    {
        temporary!(__tmp_317: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        (*fields).seconds = std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
            &(*(temporary!(
                __tmp_317 =
                    std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::seconds(
                        LvalueRef::bind(&raw const (*time)),
                    )
            ))),
        ))
    };
    {
        temporary!(__tmp_318: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*fields).precise_seconds = std::mem::replace(
                &mut (*(temporary!(
                    __tmp_318,
                    __two_digits_240(&raw mut __tmp_318, (*fields).seconds,)
                ))),
                vec![0],
            );
        }
    };
    {}
}
pub unsafe fn __set_time_243(
    fields: LvalueRef<std___format___chrono_fields>,
    time: LvalueRef<Const<std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___>>,
) {
    let fields = fields.as_ptr() as *mut std___format___chrono_fields;
    let time =
        time.as_ptr() as *const std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___;
    let width: u32 = 3 as u32;
    (*fields).is_negative =
        std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::is_negative(
            LvalueRef::bind(&raw const (*time)),
        );
    {
        temporary!(__tmp_319: std_chrono_duration_long__std_ratio_3600__1__ = ZeroInitialization::zero_init());
        (*fields).hours = std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
            &(*(temporary!(
                __tmp_319 =
                    std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::hours(
                        LvalueRef::bind(&raw const (*time)),
                    )
            ))),
        ))
    };
    {
        temporary!(__tmp_320: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        (*fields).minutes = std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
            &(*(temporary!(
                __tmp_320 =
                    std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::minutes(
                        LvalueRef::bind(&raw const (*time)),
                    )
            ))),
        ))
    };
    {
        temporary!(__tmp_321: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        (*fields).seconds = std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
            &(*(temporary!(
                __tmp_321 =
                    std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::seconds(
                        LvalueRef::bind(&raw const (*time)),
                    )
            ))),
        ))
    };
    {
        temporary!(__tmp_322: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*fields).precise_seconds = std::mem::replace(
                &mut (*(temporary!(
                    __tmp_322,
                    __two_digits_240(&raw mut __tmp_322, (*fields).seconds,)
                ))),
                vec![0],
            );
        }
    };
    {
        {
            {
                ((*fields).precise_seconds).append_chars(&['.' as libc::c_char]);
            };
            {
                temporary!(__tmp_325: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
                temporary!(__tmp_324: i64 = ZeroInitialization::zero_init());
                temporary!(__tmp_323: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (( * fields ) . precise_seconds ).append_chars(( *temporary!(__tmp_323,   { temporary!(__tmp_324 = std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_325 = std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::subseconds ( LvalueRef::bind(&raw const ( * time ) ) , ) ) ) ) ) , ) ); format_200 ( &raw mut __tmp_323 , { let mut __v: std_basic_format_string_char__long__const_unsigned_int_ref_  = ZeroInitialization::zero_init(); std_basic_format_string_char__long__const_unsigned_int_ref_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{:0{}}\0") ) ;
__v } , RvalueRef ::bind ( & mut __tmp_324 ) , LvalueRef ::bind ( & width ) , ) }   )   ).chars());
                }
            };
        }
    }
}
pub unsafe fn __unit_suffix_244(__return: *mut Vec<libc::c_char>, mut num: i64, mut den: i64) {
    if (num) == (1_i64) {
        'switch: {
            match { den } {
                __v if __v == 1_i64 => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"s".as_ptr(),
                            (0..).take_while(|&i| *(c"s".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == 10_i64 => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"ds".as_ptr(),
                            (0..).take_while(|&i| *(c"ds".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == 100_i64 => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"cs".as_ptr(),
                            (0..).take_while(|&i| *(c"cs".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == 1000_i64 => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"ms".as_ptr(),
                            (0..).take_while(|&i| *(c"ms".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == 1000000_i64 => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"us".as_ptr(),
                            (0..).take_while(|&i| *(c"us".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == 1000000000_i64 => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"ns".as_ptr(),
                            (0..).take_while(|&i| *(c"ns".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == 1000000000000_i64 => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"ps".as_ptr(),
                            (0..).take_while(|&i| *(c"ps".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == 1000000000000000_i64 => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"fs".as_ptr(),
                            (0..).take_while(|&i| *(c"fs".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == 1000000000000000000_i64 => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"as".as_ptr(),
                            (0..).take_while(|&i| *(c"as".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                _ => {}
            }
        };
    }
    if (den) != (1_i64) {
        format_194(
            __return,
            {
                let mut __v: std_basic_format_string_char__long_ref__long_ref_ =
                    ZeroInitialization::zero_init();
                std_basic_format_string_char__long_ref__long_ref_::constructor_1_1(
                    &raw mut __v,
                    &std::mem::transmute(*b"[{}/{}]s\0"),
                );
                __v
            },
            LvalueRef::bind(&mut num),
            LvalueRef::bind(&mut den),
        );
        return;
    }
    'switch: {
        match { num } {
            __v if __v == 10_i64 => {
                __return.write(
                    std::slice::from_raw_parts(
                        c"das".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"das".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec(),
                );
                return;
            }
            __v if __v == 100_i64 => {
                __return.write(
                    std::slice::from_raw_parts(
                        c"hs".as_ptr(),
                        (0..).take_while(|&i| *(c"hs".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                );
                return;
            }
            __v if __v == 1000_i64 => {
                __return.write(
                    std::slice::from_raw_parts(
                        c"ks".as_ptr(),
                        (0..).take_while(|&i| *(c"ks".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                );
                return;
            }
            __v if __v == 1000000_i64 => {
                __return.write(
                    std::slice::from_raw_parts(
                        c"Ms".as_ptr(),
                        (0..).take_while(|&i| *(c"Ms".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                );
                return;
            }
            __v if __v == 1000000000_i64 => {
                __return.write(
                    std::slice::from_raw_parts(
                        c"Gs".as_ptr(),
                        (0..).take_while(|&i| *(c"Gs".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                );
                return;
            }
            __v if __v == 1000000000000_i64 => {
                __return.write(
                    std::slice::from_raw_parts(
                        c"Ts".as_ptr(),
                        (0..).take_while(|&i| *(c"Ts".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                );
                return;
            }
            __v if __v == 1000000000000000_i64 => {
                __return.write(
                    std::slice::from_raw_parts(
                        c"Ps".as_ptr(),
                        (0..).take_while(|&i| *(c"Ps".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                );
                return;
            }
            __v if __v == 1000000000000000000_i64 => {
                __return.write(
                    std::slice::from_raw_parts(
                        c"Es".as_ptr(),
                        (0..).take_while(|&i| *(c"Es".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                );
                return;
            }
            __v if __v == 60_i64 => {
                __return.write(
                    std::slice::from_raw_parts(
                        c"min".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"min".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec(),
                );
                return;
            }
            __v if __v == 3600_i64 => {
                __return.write(
                    std::slice::from_raw_parts(
                        c"h".as_ptr(),
                        (0..).take_while(|&i| *(c"h".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                );
                return;
            }
            __v if __v == 86400_i64 => {
                __return.write(
                    std::slice::from_raw_parts(
                        c"d".as_ptr(),
                        (0..).take_while(|&i| *(c"d".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                );
                return;
            }
            _ => {}
        }
    };
    format_195(
        __return,
        {
            let mut __v: std_basic_format_string_char__long_ref_ = ZeroInitialization::zero_init();
            std_basic_format_string_char__long_ref_::constructor_1_1(
                &raw mut __v,
                &std::mem::transmute(*b"[{}]s\0"),
            );
            __v
        },
        LvalueRef::bind(&mut num),
    );
    return;
}
pub unsafe fn __weekday_name_245(mut day: u32) -> *const libc::c_char {
    let names: [*const libc::c_char; 7] = [
        c"Sunday".as_ptr(),
        c"Monday".as_ptr(),
        c"Tuesday".as_ptr(),
        c"Wednesday".as_ptr(),
        c"Thursday".as_ptr(),
        c"Friday".as_ptr(),
        c"Saturday".as_ptr(),
    ];
    if (day) > (6_u32) {
        __throw_format_error_166(c"format error: invalid weekday".as_ptr());
    }
    return names[(day) as usize];
}
pub unsafe fn __month_name_246(mut month: u32) -> *const libc::c_char {
    let names: [*const libc::c_char; 12] = [
        c"January".as_ptr(),
        c"February".as_ptr(),
        c"March".as_ptr(),
        c"April".as_ptr(),
        c"May".as_ptr(),
        c"June".as_ptr(),
        c"July".as_ptr(),
        c"August".as_ptr(),
        c"September".as_ptr(),
        c"October".as_ptr(),
        c"November".as_ptr(),
        c"December".as_ptr(),
    ];
    if ((month) < (1_u32)) || ((month) > (12_u32)) {
        __throw_format_error_166(c"format error: invalid month".as_ptr());
    }
    return names[((month).wrapping_sub(1_u32)) as usize];
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___format___chrono_writer {
    pub fields: std___format___chrono_fields,
    pub out: Vec<libc::c_char>,
}
impl std___format___chrono_writer {
    pub unsafe fn sign(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___chrono_writer;
        if (*this).fields.is_negative {
            {
                ((*this).out).append_chars(&['-' as libc::c_char]);
            };
            (*this).fields.is_negative = false;
        }
    }
    pub unsafe fn year(this: LvalueRef<Self>, mut year: i32, mut letter: libc::c_char) {
        let this = this.as_ptr() as *mut std___format___chrono_writer;
        let absolute: i32 = if (year) < (0) { -year } else { year };
        if (letter as i32) != (('y' as libc::c_char) as i32) {
            let mut century: i32 = (absolute) / (100);
            if (year) < (0) {
                {
                    ((*this).out).append_chars(&['-' as libc::c_char]);
                };
                if ((letter as i32) == (('C' as libc::c_char) as i32))
                    && (((century) * (100)) != (absolute))
                {
                    century.prefix_inc();
                }
            }
            if (century) >= (100) {
                {
                    temporary!(__tmp_326: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        ((*this).out).append_chars(
                            (*temporary!(
                                __tmp_326 = i32::format_into(
                                    (century) / (100),
                                    &mut std::fmt::NumBuffer::new()
                                )
                                .bytes()
                                .map(|__b| __b as libc::c_char)
                                .chain([0])
                                .collect::<Vec<_>>()
                            ))
                            .chars(),
                        );
                    }
                };
                century %= 100;
            }
            {
                temporary!(__tmp_327: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    ((*this).out).append_chars(
                        (*temporary!(
                            __tmp_327,
                            __two_digits_240(&raw mut __tmp_327, century as i64,)
                        ))
                        .chars(),
                    );
                }
            };
        }
        if (letter as i32) != (('C' as libc::c_char) as i32) {
            {
                temporary!(__tmp_328: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    ((*this).out).append_chars(
                        (*temporary!(
                            __tmp_328,
                            __two_digits_240(&raw mut __tmp_328, ((absolute) % (100)) as i64,)
                        ))
                        .chars(),
                    );
                }
            };
        }
    }
    pub unsafe fn week(this: LvalueRef<Self>, mut letter: libc::c_char) {
        let this = this.as_ptr() as *mut std___format___chrono_writer;
        object!(date,  std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  , |date| { temporary!(__tmp_329: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(date, LvalueRef::bind(temporary!(__tmp_329, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(&raw mut __tmp_329, LvalueRef::bind(& ( * this ) . fields . days )) ) ))  });
        object!(first, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_1());
        if (letter as i32) == (('V' as libc::c_char) as i32) {
            {
                temporary!(__tmp_331: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
                temporary!(__tmp_333: std_chrono_weekday = ZeroInitialization::zero_init());
                temporary!(__tmp_332: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
                temporary!(__tmp_330: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_330 = {
                            temporary!(
                                __tmp_331 = {
                                    let _a: *const std_chrono_weekday =
                                        &(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Thursday_232,
                                        ));
                                    operator_sub_202(
                                        LvalueRef::bind(_a),
                                        LvalueRef::bind(
                                            &(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Monday_231,
                                            )),
                                        ),
                                    )
                                }
                            );
                            temporary!(
                                __tmp_332 = {
                                    temporary!(
                                        __tmp_333,
                                        std_chrono_weekday::constructor_3(
                                            &raw mut __tmp_333,
                                            LvalueRef::bind(&date)
                                        )
                                    );
                                    operator_sub_202(
                                        LvalueRef::bind(&mut __tmp_333),
                                        LvalueRef::bind(
                                            &(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Monday_231,
                                            )),
                                        ),
                                    )
                                }
                            );
                            operator_sub_93(
                                LvalueRef::bind(&mut __tmp_331),
                                LvalueRef::bind(&mut __tmp_332),
                            )
                        }
                    );
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ :: operator_add_assign ( LvalueRef::bind(&raw mut date ) , LvalueRef ::bind ( & mut __tmp_330 ) , )
                }
            };
            {
                temporary!(__tmp_337: std_chrono_year_month_day = ZeroInitialization::zero_init());
                temporary!(__tmp_336: std_chrono_year = ZeroInitialization::zero_init());
                temporary!(__tmp_335: std_chrono_year_month = ZeroInitialization::zero_init());
                temporary!(__tmp_334: std_chrono_year_month_day = ZeroInitialization::zero_init());
                first = std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_334 =   { temporary!(__tmp_335 =   { temporary!(__tmp_336 = std_chrono_year_month_day::year ( LvalueRef::bind(& ( * (temporary!(__tmp_337, std_chrono_year_month_day::constructor_3(&raw mut __tmp_337, LvalueRef::bind(& date )) ) ) ) ) , ) ); operator_div_219 ( LvalueRef ::bind ( & mut __tmp_336 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut January_229)) ) , ) }   ); operator_div_221 ( LvalueRef ::bind ( & mut __tmp_335 ) , 1 , ) }   ) ) ) ) , )
            };
        } else {
            let start: std_chrono_weekday = if (letter as i32) == (('U' as libc::c_char) as i32) {
                *std::cell::LazyCell::force_mut(&mut *&raw mut Sunday_230)
            } else {
                *std::cell::LazyCell::force_mut(&mut *&raw mut Monday_231)
            };
            {
                temporary!(__tmp_340: std_chrono_year = ZeroInitialization::zero_init());
                temporary!(__tmp_339: std_chrono_year_month = ZeroInitialization::zero_init());
                temporary!(__tmp_341: std_chrono_weekday_indexed = ZeroInitialization::zero_init());
                temporary!(__tmp_338: std_chrono_year_month_weekday = ZeroInitialization::zero_init());
                first = std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_338 =   { temporary!(__tmp_339 =   { temporary!(__tmp_340, std_chrono_year::constructor_2(&raw mut __tmp_340, ( * this ) . fields . year ) ); operator_div_219 ( LvalueRef ::bind ( & mut __tmp_340 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut January_229)) ) , ) }   ); temporary!(__tmp_341 = std_chrono_weekday :: operator_index_15 ( LvalueRef::bind(&raw const start ) , 1_u32 , ) ); operator_div_222 ( LvalueRef ::bind ( & mut __tmp_339 ) , LvalueRef ::bind ( & mut __tmp_341 ) , ) }   ) ) ) ) , )
            };
        }
        let n: i64 = {
            temporary!(__tmp_342: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_342 = {
                        let _a: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & date ;
                        operator_sub_120(LvalueRef::bind(_a), LvalueRef::bind(&first))
                    }
                ))),
            ))
        };
        {
            temporary!(__tmp_343: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                ((*this).out).append_chars(
                    (*temporary!(
                        __tmp_343,
                        __two_digits_240(
                            &raw mut __tmp_343,
                            if (n) < (0_i64) {
                                0_i64
                            } else {
                                ((n) / (7_i64)) + (1_i64)
                            },
                        )
                    ))
                    .chars(),
                );
            }
        };
    }
    pub unsafe fn zone_offset(this: LvalueRef<Self>, mut with_colon: bool) {
        let this = this.as_ptr() as *mut std___format___chrono_writer;
        if !((*this).fields.has_offset) {
            std___format___chrono_writer::no_time_zone();
        }
        let offset: i64 = if ((*this).fields.offset) < (0_i64) {
            -(*this).fields.offset
        } else {
            (*this).fields.offset
        };
        {
            ((*this).out).append_chars(&[if ((*this).fields.offset) < (0_i64) {
                '-' as libc::c_char
            } else {
                '+' as libc::c_char
            }]);
        };
        {
            temporary!(__tmp_344: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                ((*this).out).append_chars(
                    (*temporary!(
                        __tmp_344,
                        __two_digits_240(&raw mut __tmp_344, (offset) / (3600_i64),)
                    ))
                    .chars(),
                );
            }
        };
        if with_colon {
            {
                ((*this).out).append_chars(&[':' as libc::c_char]);
            };
        }
        {
            temporary!(__tmp_345: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                ((*this).out).append_chars(
                    (*temporary!(
                        __tmp_345,
                        __two_digits_240(&raw mut __tmp_345, ((offset) / (60_i64)) % (60_i64),)
                    ))
                    .chars(),
                );
            }
        };
    }
    pub unsafe fn no_time_zone() {
        __throw_format_error_166(c"format error: no timezone available for %Z or %z".as_ptr());
    }
    pub unsafe fn convert(
        this: LvalueRef<Self>,
        mut letter: libc::c_char,
        mut modifier: libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std___format___chrono_writer;
        'switch: {
            match { letter as i32 } {
                __v if __v == (('a' as libc::c_char) as i32) => {
                    {
                        temporary!(__tmp_347: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                        temporary!(__tmp_346: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                        {
                            let _self_: *mut Vec<libc::c_char> = &mut (*this).out;
                            temporary!(__tmp_346 = std_basic_string_view_char__std_char_traits_char__::substr ( LvalueRef::bind(& ( * (temporary!(__tmp_347, std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __tmp_347, __weekday_name_245 ( ( * this ) . fields . weekday , ) ) ) ) ) ) , 0_usize , 3_usize , ) );
                            basic_string_operator_PlusEqual_247(
                                LvalueRef::bind(_self_),
                                LvalueRef::bind(&mut __tmp_346),
                            )
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('A' as libc::c_char) as i32) => {
                    {
                        let mut __tmp_348 = { __weekday_name_245((*this).fields.weekday) };
                        let __s = ::std::slice::from_raw_parts(__tmp_348, libc::strlen(__tmp_348))
                            .to_vec();
                        ((*this).out).append_chars(&__s);
                    };
                    break 'switch;
                }
                __v if __v == (('b' as libc::c_char) as i32)
                    || __v == (('h' as libc::c_char) as i32) =>
                {
                    {
                        temporary!(__tmp_350: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                        temporary!(__tmp_349: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                        {
                            let _self_: *mut Vec<libc::c_char> = &mut (*this).out;
                            temporary!(__tmp_349 = std_basic_string_view_char__std_char_traits_char__::substr ( LvalueRef::bind(& ( * (temporary!(__tmp_350, std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __tmp_350, __month_name_246 ( ( * this ) . fields . month , ) ) ) ) ) ) , 0_usize , 3_usize , ) );
                            basic_string_operator_PlusEqual_247(
                                LvalueRef::bind(_self_),
                                LvalueRef::bind(&mut __tmp_349),
                            )
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('B' as libc::c_char) as i32) => {
                    {
                        let mut __tmp_351 = { __month_name_246((*this).fields.month) };
                        let __s = ::std::slice::from_raw_parts(__tmp_351, libc::strlen(__tmp_351))
                            .to_vec();
                        ((*this).out).append_chars(&__s);
                    };
                    break 'switch;
                }
                __v if __v == (('c' as libc::c_char) as i32) => {
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'a' as libc::c_char,
                        0 as libc::c_char,
                    );
                    {
                        ((*this).out).append_chars(&[' ' as libc::c_char]);
                    };
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'b' as libc::c_char,
                        0 as libc::c_char,
                    );
                    {
                        ((*this).out).append_chars(&[' ' as libc::c_char]);
                    };
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'e' as libc::c_char,
                        0 as libc::c_char,
                    );
                    {
                        ((*this).out).append_chars(&[' ' as libc::c_char]);
                    };
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'X' as libc::c_char,
                        0 as libc::c_char,
                    );
                    {
                        ((*this).out).append_chars(&[' ' as libc::c_char]);
                    };
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'Y' as libc::c_char,
                        0 as libc::c_char,
                    );
                    break 'switch;
                }
                __v if __v == (('C' as libc::c_char) as i32)
                    || __v == (('y' as libc::c_char) as i32)
                    || __v == (('Y' as libc::c_char) as i32) =>
                {
                    {
                        let _year: i32 = (*this).fields.year;
                        std___format___chrono_writer::year(LvalueRef::bind(this), _year, letter)
                    };
                    break 'switch;
                }
                __v if __v == (('d' as libc::c_char) as i32) => {
                    {
                        temporary!(__tmp_352: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_352,
                                    __two_digits_240(&raw mut __tmp_352, (*this).fields.day as i64,)
                                ))
                                .chars(),
                            );
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('e' as libc::c_char) as i32) => {
                    {
                        temporary!(__tmp_353: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_353,
                                    __two_digits_240(&raw mut __tmp_353, (*this).fields.day as i64,)
                                ))
                                .chars(),
                            );
                        }
                    };
                    if ((*this).fields.day) < (10_u32) {
                        (*{
                            let __idx = (((*this).out).len() - 1).wrapping_sub(2_usize);
                            &mut (&mut (*this)).out[__idx]
                        }) = ' ' as libc::c_char;
                    }
                    break 'switch;
                }
                __v if __v == (('D' as libc::c_char) as i32)
                    || __v == (('x' as libc::c_char) as i32) =>
                {
                    {
                        temporary!(__tmp_354: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_354,
                                    __two_digits_240(
                                        &raw mut __tmp_354,
                                        (*this).fields.month as i64,
                                    )
                                ))
                                .chars(),
                            );
                        }
                    };
                    {
                        ((*this).out).append_chars(&['/' as libc::c_char]);
                    };
                    {
                        temporary!(__tmp_355: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_355,
                                    __two_digits_240(&raw mut __tmp_355, (*this).fields.day as i64,)
                                ))
                                .chars(),
                            );
                        }
                    };
                    {
                        ((*this).out).append_chars(&['/' as libc::c_char]);
                    };
                    {
                        let _year: i32 = (*this).fields.year;
                        std___format___chrono_writer::year(
                            LvalueRef::bind(this),
                            _year,
                            'y' as libc::c_char,
                        )
                    };
                    break 'switch;
                }
                __v if __v == (('F' as libc::c_char) as i32) => {
                    {
                        temporary!(__tmp_356: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_356,
                                    format_196(
                                        &raw mut __tmp_356,
                                        {
                                            let mut __v: std_basic_format_string_char__int_ref_ =
                                                ZeroInitialization::zero_init();
                                            std_basic_format_string_char__int_ref_::constructor_1_1(
                                                &raw mut __v,
                                                &std::mem::transmute(*b"{:04}-\0"),
                                            );
                                            __v
                                        },
                                        LvalueRef::bind(&mut (*this).fields.year),
                                    )
                                ))
                                .chars(),
                            );
                        }
                    };
                    {
                        temporary!(__tmp_357: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_357,
                                    __two_digits_240(
                                        &raw mut __tmp_357,
                                        (*this).fields.month as i64,
                                    )
                                ))
                                .chars(),
                            );
                        }
                    };
                    {
                        ((*this).out).append_chars(&['-' as libc::c_char]);
                    };
                    {
                        temporary!(__tmp_358: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_358,
                                    __two_digits_240(&raw mut __tmp_358, (*this).fields.day as i64,)
                                ))
                                .chars(),
                            );
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('g' as libc::c_char) as i32)
                    || __v == (('G' as libc::c_char) as i32) =>
                {
                    object!(date,  std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  , |date| { temporary!(__tmp_359: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(date, LvalueRef::bind(temporary!(__tmp_359, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(&raw mut __tmp_359, LvalueRef::bind(& ( * this ) . fields . days )) ) ))  });
                    let thursday : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_362: i32 = ZeroInitialization::zero_init());temporary!(__tmp_361: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());temporary!(__tmp_360: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());temporary!(__tmp_364: std_chrono_weekday = ZeroInitialization::zero_init());temporary!(__tmp_363: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());  { temporary!(__tmp_360 =   { let _t: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & date ; temporary!(__tmp_361, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(&raw mut __tmp_361, LvalueRef::bind(temporary!(__tmp_362 = 3 ) )) ); operator_add_116 ( LvalueRef ::bind ( _t ) , LvalueRef ::bind ( & mut __tmp_361 ) , ) }   ); temporary!(__tmp_363 =     { temporary!(__tmp_364, std_chrono_weekday::constructor_3(&raw mut __tmp_364, LvalueRef::bind(& date )) ); operator_sub_202 ( LvalueRef ::bind ( & mut __tmp_364 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut Monday_231)) ) , ) }     ); operator_sub_119 ( LvalueRef ::bind ( & mut __tmp_360 ) , LvalueRef ::bind ( & mut __tmp_363 ) , ) }   } ;
                    {
                        temporary!(__tmp_366: std_chrono_year_month_day = ZeroInitialization::zero_init());
                        temporary!(__tmp_365: std_chrono_year = ZeroInitialization::zero_init());
                        std___format___chrono_writer::year(
                            LvalueRef::bind(this),
                            std_chrono_year::to_i32(LvalueRef::bind(
                                &(*(temporary!(
                                    __tmp_365 = std_chrono_year_month_day::year(LvalueRef::bind(
                                        &(*(temporary!(
                                            __tmp_366,
                                            std_chrono_year_month_day::constructor_3(
                                                &raw mut __tmp_366,
                                                LvalueRef::bind(&thursday)
                                            )
                                        )))
                                    ),)
                                ))),
                            )),
                            if (letter as i32) == (('g' as libc::c_char) as i32) {
                                'y' as libc::c_char
                            } else {
                                'Y' as libc::c_char
                            },
                        )
                    };
                    break 'switch;
                }
                __v if __v == (('H' as libc::c_char) as i32) => {
                    std___format___chrono_writer::sign(LvalueRef::bind(this));
                    {
                        temporary!(__tmp_367: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_367,
                                    __two_digits_240(&raw mut __tmp_367, (*this).fields.hours,)
                                ))
                                .chars(),
                            );
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('I' as libc::c_char) as i32) => {
                    std___format___chrono_writer::sign(LvalueRef::bind(this));
                    {
                        temporary!(__tmp_368: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_368,
                                    __two_digits_240(
                                        &raw mut __tmp_368,
                                        if ((*this).fields.hours) == (0_i64) {
                                            12_i64
                                        } else {
                                            if ((*this).fields.hours) > (12_i64) {
                                                ((*this).fields.hours) - (12_i64)
                                            } else {
                                                (*this).fields.hours
                                            }
                                        },
                                    )
                                ))
                                .chars(),
                            );
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('j' as libc::c_char) as i32) => {
                    std___format___chrono_writer::sign(LvalueRef::bind(this));
                    if (((*this).fields.parts) & (128 as i32)) != 0 {
                        {
                            temporary!(__tmp_369: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            {
                                ((*this).out).append_chars(
                                    (*temporary!(
                                        __tmp_369 = i64::format_into(
                                            (*this).fields.days,
                                            &mut std::fmt::NumBuffer::new()
                                        )
                                        .bytes()
                                        .map(|__b| __b as libc::c_char)
                                        .chain([0])
                                        .collect::<Vec<_>>()
                                    ))
                                    .chars(),
                                );
                            }
                        };
                    } else {
                        let first : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_372: std_chrono_year = ZeroInitialization::zero_init());temporary!(__tmp_371: std_chrono_year_month = ZeroInitialization::zero_init());temporary!(__tmp_370: std_chrono_year_month_day = ZeroInitialization::zero_init());std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_370 =   { temporary!(__tmp_371 =   { temporary!(__tmp_372, std_chrono_year::constructor_2(&raw mut __tmp_372, ( * this ) . fields . year ) ); operator_div_219 ( LvalueRef ::bind ( & mut __tmp_372 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut January_229)) ) , ) }   ); operator_div_221 ( LvalueRef ::bind ( & mut __tmp_371 ) , 1 , ) }   ) ) ) ) , ) } ;
                        {
                            temporary!(__tmp_375: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
                            temporary!(__tmp_374: i64 = ZeroInitialization::zero_init());
                            temporary!(__tmp_373: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            {
                                (( * this ) . out ).append_chars(( *temporary!(__tmp_373,   { temporary!(__tmp_374 =   (   ( ( * this ) . fields . days ) + ( 1_i64 )   ) - ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_375 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const first ) , ) ) ) ) ) , ) )   ); format_197 ( &raw mut __tmp_373 , { let mut __v: std_basic_format_string_char__long_  = ZeroInitialization::zero_init(); std_basic_format_string_char__long_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{:03}\0") ) ;
__v } , RvalueRef ::bind ( & mut __tmp_374 ) , ) }   )   ).chars());
                            }
                        };
                    }
                    break 'switch;
                }
                __v if __v == (('m' as libc::c_char) as i32) => {
                    {
                        temporary!(__tmp_376: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_376,
                                    __two_digits_240(
                                        &raw mut __tmp_376,
                                        (*this).fields.month as i64,
                                    )
                                ))
                                .chars(),
                            );
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('M' as libc::c_char) as i32) => {
                    std___format___chrono_writer::sign(LvalueRef::bind(this));
                    {
                        temporary!(__tmp_377: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_377,
                                    __two_digits_240(&raw mut __tmp_377, (*this).fields.minutes,)
                                ))
                                .chars(),
                            );
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('n' as libc::c_char) as i32) => {
                    {
                        ((*this).out).append_chars(&['\n' as libc::c_char]);
                    };
                    break 'switch;
                }
                __v if __v == (('p' as libc::c_char) as i32) => {
                    {
                        let mut __tmp_378 = {
                            (*if ((*this).fields.hours) >= (12_i64) {
                                c"PM".as_ptr().cast::<[libc::c_char; 3]>()
                            } else {
                                c"AM".as_ptr().cast::<[libc::c_char; 3]>()
                            })
                            .as_ptr()
                        };
                        let __s = ::std::slice::from_raw_parts(__tmp_378, libc::strlen(__tmp_378))
                            .to_vec();
                        ((*this).out).append_chars(&__s);
                    };
                    break 'switch;
                }
                __v if __v == (('q' as libc::c_char) as i32) => {
                    {
                        ((*this).out).append_chars(((*this).fields.unit).chars());
                    };
                    break 'switch;
                }
                __v if __v == (('Q' as libc::c_char) as i32) => {
                    std___format___chrono_writer::sign(LvalueRef::bind(this));
                    {
                        ((*this).out).append_chars(((*this).fields.count).chars());
                    };
                    break 'switch;
                }
                __v if __v == (('r' as libc::c_char) as i32) => {
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'I' as libc::c_char,
                        0 as libc::c_char,
                    );
                    {
                        ((*this).out).append_chars(&[':' as libc::c_char]);
                    };
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'M' as libc::c_char,
                        0 as libc::c_char,
                    );
                    {
                        ((*this).out).append_chars(&[':' as libc::c_char]);
                    };
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'S' as libc::c_char,
                        'O' as libc::c_char,
                    );
                    {
                        ((*this).out).append_chars(&[' ' as libc::c_char]);
                    };
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'p' as libc::c_char,
                        0 as libc::c_char,
                    );
                    break 'switch;
                }
                __v if __v == (('R' as libc::c_char) as i32) => {
                    std___format___chrono_writer::sign(LvalueRef::bind(this));
                    {
                        temporary!(__tmp_379: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            (( * this ) . out ).append_chars(( *temporary!(__tmp_379, format_195 ( &raw mut __tmp_379 , { let mut __v: std_basic_format_string_char__long_ref_  = ZeroInitialization::zero_init(); std_basic_format_string_char__long_ref_::constructor_1_2(&raw mut __v, & std::mem::transmute(*b"{:02}:\0") ) ;
__v } , LvalueRef ::bind ( & mut ( * this ) . fields . hours ) , ) )   ).chars());
                        }
                    };
                    {
                        temporary!(__tmp_380: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_380,
                                    __two_digits_240(&raw mut __tmp_380, (*this).fields.minutes,)
                                ))
                                .chars(),
                            );
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('S' as libc::c_char) as i32) => {
                    std___format___chrono_writer::sign(LvalueRef::bind(this));
                    {
                        temporary!(__tmp_381: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            ((*this).out).append_chars(
                                (*temporary!(
                                    __tmp_381,
                                    if modifier != 0 {
                                        __two_digits_240(
                                            &raw mut __tmp_381,
                                            (*this).fields.seconds,
                                        );
                                    } else {
                                        (&raw mut __tmp_381)
                                            .write(((*this).fields.precise_seconds).clone());
                                    }
                                ))
                                .chars(),
                            );
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('t' as libc::c_char) as i32) => {
                    {
                        ((*this).out).append_chars(&['\t' as libc::c_char]);
                    };
                    break 'switch;
                }
                __v if __v == (('T' as libc::c_char) as i32) => {
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'R' as libc::c_char,
                        0 as libc::c_char,
                    );
                    {
                        ((*this).out).append_chars(&[':' as libc::c_char]);
                    };
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'S' as libc::c_char,
                        0 as libc::c_char,
                    );
                    break 'switch;
                }
                __v if __v == (('u' as libc::c_char) as i32) => {
                    {
                        ((*this).out).append_chars(&[
                            ((('0' as libc::c_char) as u32).wrapping_add(
                                if (*this).fields.weekday != 0 {
                                    (*this).fields.weekday
                                } else {
                                    7_u32
                                },
                            )) as libc::c_char,
                        ]);
                    };
                    break 'switch;
                }
                __v if __v == (('U' as libc::c_char) as i32)
                    || __v == (('V' as libc::c_char) as i32)
                    || __v == (('W' as libc::c_char) as i32) =>
                {
                    std___format___chrono_writer::week(LvalueRef::bind(this), letter);
                    break 'switch;
                }
                __v if __v == (('w' as libc::c_char) as i32) => {
                    {
                        ((*this).out).append_chars(&[((('0' as libc::c_char) as u32)
                            .wrapping_add((*this).fields.weekday))
                            as libc::c_char]);
                    };
                    break 'switch;
                }
                __v if __v == (('X' as libc::c_char) as i32) => {
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'R' as libc::c_char,
                        0 as libc::c_char,
                    );
                    {
                        ((*this).out).append_chars(&[':' as libc::c_char]);
                    };
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(this),
                        'S' as libc::c_char,
                        'O' as libc::c_char,
                    );
                    break 'switch;
                }
                __v if __v == (('z' as libc::c_char) as i32) => {
                    std___format___chrono_writer::zone_offset(
                        LvalueRef::bind(this),
                        (modifier as i32) != (0),
                    );
                    break 'switch;
                }
                __v if __v == (('Z' as libc::c_char) as i32) => {
                    if !((*this).fields.has_abbreviation) {
                        std___format___chrono_writer::no_time_zone();
                    }
                    {
                        ((*this).out).append_chars(((*this).fields.abbreviation).chars());
                    };
                    break 'switch;
                }
                __v if __v == (('%' as libc::c_char) as i32) => {
                    {
                        ((*this).out).append_chars(&['%' as libc::c_char]);
                    };
                    break 'switch;
                }
                _ => {}
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___format___chrono_writer>) {
        let _a0 = _a0.as_ptr() as *mut std___format___chrono_writer;
        std___format___chrono_fields::constructor_3(
            &raw mut (*this).fields,
            RvalueRef::bind(&mut (*_a0).fields),
        );
        (&raw mut (*this).out).write(std::mem::replace(&mut (*_a0).out, vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___format___chrono_fields::constructor_1(&raw mut (*this).fields);
        (&raw mut (*this).out).write(vec![0]);
    }
}
pub unsafe fn __write_chrono_248(
    __return: *mut Vec<libc::c_char>,
    fields: LvalueRef<Const<std___format___chrono_fields>>,
    mut spec: std_basic_string_view_char__std_char_traits_char__,
) {
    let fields = fields.as_ptr() as *const std___format___chrono_fields;
    let mut text: Vec<libc::c_char> = vec![0];
    let _dtor_text = DestroyGuard::new(&raw mut text);
    object!(writer, std___format___chrono_writer::constructor_1());
    assign!(writer.fields = *fields);
    {
        let mut i: usize = 0_usize;
        'loop_: while (i)
            < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const spec,
            )))
        {
            'for_body: {
                if ((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const spec),
                    i,
                ))
                .as_ptr() as *const libc::c_char)) as i32)
                    != (('%' as libc::c_char) as i32)
                {
                    {
                        let mut __tmp_382 = {
                            *((std_basic_string_view_char__std_char_traits_char__::operator_index(
                                LvalueRef::bind(&raw const spec),
                                i,
                            ))
                            .as_ptr() as *const libc::c_char)
                        };
                        (text).append_chars(&[__tmp_382]);
                    };
                    break 'for_body;
                }
                i.prefix_inc();
                let mut modifier: libc::c_char = 0 as libc::c_char;
                if ((i)
                    < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        &raw const spec,
                    ))))
                    && ((((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                        LvalueRef::bind(&raw const spec),
                        i,
                    ))
                    .as_ptr() as *const libc::c_char)) as i32)
                        == (('E' as libc::c_char) as i32))
                        || (((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(&raw const spec),
                            i,
                        ))
                        .as_ptr() as *const libc::c_char)) as i32)
                            == (('O' as libc::c_char) as i32)))
                {
                    modifier =
                        (*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(&raw const spec),
                            i,
                        ))
                        .as_ptr() as *const libc::c_char)) as libc::c_char;
                    i.prefix_inc();
                }
                let letter: libc::c_char =
                    (*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                        LvalueRef::bind(&raw const spec),
                        i,
                    ))
                    .as_ptr() as *const libc::c_char)) as libc::c_char;
                std___format___chrono_writer::convert(
                    LvalueRef::bind(&raw mut writer),
                    letter,
                    modifier,
                );
                {
                    temporary!(__tmp_383: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                    temporary!(__tmp_384: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_383 = RandomAccessIterator::Vec((writer.out).as_mut_ptr())
                        );
                        temporary!(
                            __tmp_384 = RandomAccessIterator::Vec(
                                (writer.out).as_mut_ptr().add((writer.out).len() - 1)
                            )
                        );
                        basic_string_append_249(
                            LvalueRef::bind(&mut text),
                            ParameterObject::bind(&mut __tmp_383),
                            ParameterObject::bind(&mut __tmp_384),
                        )
                    }
                };
                {
                    (writer.out).clear();
                    (writer.out).push(0)
                };
            }
            i.prefix_inc();
        }
    }
    __return.write(std::mem::replace(&mut text, vec![0]));
    return;
}
pub unsafe fn __write_chrono_250(
    __return: *mut Vec<libc::c_char>,
    fields: LvalueRef<Const<std___format___chrono_fields>>,
    mut spec: *const libc::c_char,
) {
    let fields = fields.as_ptr() as *const std___format___chrono_fields;
    __write_chrono_248(__return, LvalueRef::bind(fields), {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, spec);
        __v
    });
    return;
}
pub unsafe fn __time_point_fields_251(
    __return: *mut std___format___chrono_fields,
    time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) {
    let time = time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let fields: *mut std___format___chrono_fields = __return as *mut std___format___chrono_fields;
    std___format___chrono_fields::constructor_1(__return);
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    let date: std_chrono_duration_long__std_ratio_86400__1__ = floor_108(LvalueRef::bind(time));
    {
        temporary!(__tmp_385: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_385, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __tmp_385, LvalueRef::bind(& date )) );
            __set_date_241(LvalueRef::bind(fields), LvalueRef::bind(&mut __tmp_385))
        }
    };
    {
        temporary!(__tmp_386: std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_386,
                std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::constructor_2(
                    &raw mut __tmp_386,
                    {
                        let _a: *const std_chrono_duration_long__std_ratio_1__1__ = time;
                        operator_sub_97(LvalueRef::bind(_a), LvalueRef::bind(&date))
                    }
                )
            );
            __set_time_242(LvalueRef::bind(fields), LvalueRef::bind(&mut __tmp_386))
        }
    };
    (*fields).parts = 31 as i32;
    _returned_fields.release();
    return;
}
pub unsafe fn __time_point_fields_252(
    __return: *mut std___format___chrono_fields,
    time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) {
    let time = time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let fields: *mut std___format___chrono_fields = __return as *mut std___format___chrono_fields;
    std___format___chrono_fields::constructor_1(__return);
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    let date: std_chrono_duration_long__std_ratio_86400__1__ = floor_109(LvalueRef::bind(time));
    {
        temporary!(__tmp_387: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_387, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __tmp_387, LvalueRef::bind(& date )) );
            __set_date_241(LvalueRef::bind(fields), LvalueRef::bind(&mut __tmp_387))
        }
    };
    {
        temporary!(__tmp_388: std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_388,
                std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::constructor_2(
                    &raw mut __tmp_388,
                    {
                        let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = time;
                        operator_sub_98(LvalueRef::bind(_a), LvalueRef::bind(&date))
                    }
                )
            );
            __set_time_243(LvalueRef::bind(fields), LvalueRef::bind(&mut __tmp_388))
        }
    };
    (*fields).parts = 31 as i32;
    _returned_fields.release();
    return;
}
pub unsafe fn __fields_253(
    __return: *mut std___format___chrono_fields,
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) {
    let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let fields: *mut std___format___chrono_fields = __return as *mut std___format___chrono_fields;
    {
        temporary!(__tmp_389: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_389 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * time ) ) , ) );
            __time_point_fields_251(__return, LvalueRef::bind(&mut __tmp_389))
        }
    };
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    (*fields).parts = 63 as i32;
    (*fields).has_abbreviation = true;
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"UTC".as_ptr(), libc::strlen(c"UTC".as_ptr())).to_vec();
        __s.push(0);
        ((*fields).abbreviation) = __s;
    };
    (*fields).has_offset = true;
    _returned_fields.release();
    return;
}
pub unsafe fn __fields_254(
    __return: *mut std___format___chrono_fields,
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >>,
) {
    let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___  ;
    let fields: *mut std___format___chrono_fields = __return as *mut std___format___chrono_fields;
    {
        temporary!(__tmp_390: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_390 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___::time_since_epoch ( LvalueRef::bind(&raw const ( * time ) ) , ) );
            __time_point_fields_252(__return, LvalueRef::bind(&mut __tmp_390))
        }
    };
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    (*fields).parts = 63 as i32;
    (*fields).has_abbreviation = true;
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"UTC".as_ptr(), libc::strlen(c"UTC".as_ptr())).to_vec();
        __s.push(0);
        ((*fields).abbreviation) = __s;
    };
    (*fields).has_offset = true;
    _returned_fields.release();
    return;
}
pub unsafe fn __fields_255(
    __return: *mut std___format___chrono_fields,
    time: LvalueRef<
        Const<
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
        >,
    >,
) {
    let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___  ;
    {
        temporary!(__tmp_391: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_391 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * time ) ) , ) );
            __time_point_fields_251(__return, LvalueRef::bind(&mut __tmp_391))
        }
    };
    return;
}
pub unsafe fn __fields_256(
    __return: *mut std___format___chrono_fields,
    d: LvalueRef<Const<std_chrono_day>>,
) {
    let d = d.as_ptr() as *const std_chrono_day;
    let fields: *mut std___format___chrono_fields = __return as *mut std___format___chrono_fields;
    std___format___chrono_fields::constructor_1(__return);
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    (*fields).parts = 4 as i32;
    (*fields).day = std_chrono_day::to_u32(LvalueRef::bind(&raw const (*d)));
    _returned_fields.release();
    return;
}
pub unsafe fn __fields_257(
    __return: *mut std___format___chrono_fields,
    m: LvalueRef<Const<std_chrono_month>>,
) {
    let m = m.as_ptr() as *const std_chrono_month;
    let fields: *mut std___format___chrono_fields = __return as *mut std___format___chrono_fields;
    std___format___chrono_fields::constructor_1(__return);
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    (*fields).parts = 2 as i32;
    (*fields).month = std_chrono_month::to_u32(LvalueRef::bind(&raw const (*m)));
    _returned_fields.release();
    return;
}
pub unsafe fn __fields_258(
    __return: *mut std___format___chrono_fields,
    day: LvalueRef<Const<std_chrono_weekday>>,
) {
    let day = day.as_ptr() as *const std_chrono_weekday;
    let fields: *mut std___format___chrono_fields = __return as *mut std___format___chrono_fields;
    std___format___chrono_fields::constructor_1(__return);
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    (*fields).parts = 8 as i32;
    (*fields).weekday = std_chrono_weekday::c_encoding(LvalueRef::bind(&raw const (*day)));
    _returned_fields.release();
    return;
}
pub unsafe fn __fields_259(
    __return: *mut std___format___chrono_fields,
    date: LvalueRef<Const<std_chrono_year_month_day>>,
) {
    let date = date.as_ptr() as *const std_chrono_year_month_day;
    let fields: *mut std___format___chrono_fields = __return as *mut std___format___chrono_fields;
    std___format___chrono_fields::constructor_1(__return);
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    {
        temporary!(__tmp_392: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_392 = std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const ( * date ) ) , ) );
            __set_date_241(LvalueRef::bind(fields), LvalueRef::bind(&mut __tmp_392))
        }
    };
    {
        temporary!(__tmp_393: std_chrono_year = ZeroInitialization::zero_init());
        (*fields).year = std_chrono_year::to_i32(LvalueRef::bind(
            &(*(temporary!(
                __tmp_393 = std_chrono_year_month_day::year(LvalueRef::bind(&raw const (*date)),)
            ))),
        ))
    };
    {
        temporary!(__tmp_394: std_chrono_month = ZeroInitialization::zero_init());
        (*fields).month = std_chrono_month::to_u32(LvalueRef::bind(
            &(*(temporary!(
                __tmp_394 = std_chrono_year_month_day::month(LvalueRef::bind(&raw const (*date)),)
            ))),
        ))
    };
    {
        temporary!(__tmp_395: std_chrono_day = ZeroInitialization::zero_init());
        (*fields).day = std_chrono_day::to_u32(LvalueRef::bind(
            &(*(temporary!(
                __tmp_395 = std_chrono_year_month_day::day(LvalueRef::bind(&raw const (*date)),)
            ))),
        ))
    };
    (*fields).parts = 15 as i32;
    _returned_fields.release();
    return;
}
pub unsafe fn __text_260(__return: *mut Vec<libc::c_char>, d: LvalueRef<Const<std_chrono_day>>) {
    let d = d.as_ptr() as *const std_chrono_day;
    object!(text, Vec<libc::c_char>, |text| {
        temporary!(__tmp_396: std___format___chrono_fields = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_396,
                __fields_256(&raw mut __tmp_396, LvalueRef::bind(d),)
            );
            __write_chrono_250(text, LvalueRef::bind(&mut __tmp_396), c"%d".as_ptr())
        }
    });
    if !(std_chrono_day::ok(LvalueRef::bind(&raw const (*d)))) {
        {
            temporary!(__tmp_398: u32 = ZeroInitialization::zero_init());
            temporary!(__tmp_397: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                text = std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_397 = {
                            let mut __tmp2 = {
                                let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
                                {
                                    temporary!(
                                        __tmp_398 = std_chrono_day::to_u32(LvalueRef::bind(
                                            &raw const (*d)
                                        ),)
                                    );
                                    format_198(
                                        &raw mut __v,
                                        {
                                            let mut __v: std_basic_format_string_char__unsigned_int_  = ZeroInitialization::zero_init();
                                            std_basic_format_string_char__unsigned_int_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{:02}\0") ) ;
                                            __v
                                        },
                                        RvalueRef::bind(&mut __tmp_398),
                                    )
                                };
                                __v
                            };
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c" is not a valid day".as_ptr(),
                                (0..)
                                    .position(|i| *(c" is not a valid day".as_ptr()).add(i) == 0)
                                    .unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        }
                    ))),
                    vec![0],
                );
            }
        };
    }
    __return.write(std::mem::replace(&mut text, vec![0]));
    return;
}
pub unsafe fn __text_261(__return: *mut Vec<libc::c_char>, m: LvalueRef<Const<std_chrono_month>>) {
    let m = m.as_ptr() as *const std_chrono_month;
    {
        temporary!(__tmp_399: std___format___chrono_fields = ZeroInitialization::zero_init());
        if std_chrono_month::ok(LvalueRef::bind(&raw const (*m))) {
            {
                temporary!(
                    __tmp_399,
                    __fields_257(&raw mut __tmp_399, LvalueRef::bind(m),)
                );
                __write_chrono_250(__return, LvalueRef::bind(&mut __tmp_399), c"%b".as_ptr())
            };
        } else {
            (__return).write({
                let mut __tmp2 = u32::format_into(
                    std_chrono_month::to_u32(LvalueRef::bind(&raw const (*m))),
                    &mut std::fmt::NumBuffer::new(),
                )
                .bytes()
                .map(|__b| __b as libc::c_char)
                .chain([0])
                .collect::<Vec<_>>();
                __tmp2.pop();
                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                    c" is not a valid month".as_ptr(),
                    (0..)
                        .position(|i| *(c" is not a valid month".as_ptr()).add(i) == 0)
                        .unwrap(),
                ));
                __tmp2.push(0);
                __tmp2
            });
        }
    };
    return;
}
pub unsafe fn __text_262(__return: *mut Vec<libc::c_char>, y: LvalueRef<Const<std_chrono_year>>) {
    let y = y.as_ptr() as *const std_chrono_year;
    let n: i32 = std_chrono_year::to_i32(LvalueRef::bind(&raw const (*y)));
    object!(text, Vec<libc::c_char>, |text| {
        temporary!(__tmp_400: *const libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_401: i32 = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_400 = if (n) < (0) {
                    c"-".as_ptr()
                } else {
                    c"".as_ptr()
                }
            );
            temporary!(__tmp_401 = if (n) < (0) { -n } else { n });
            format_199(
                text,
                {
                    let mut __v: std_basic_format_string_char__const_char_ptr__int_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__const_char_ptr__int_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{}{:04}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_400),
                RvalueRef::bind(&mut __tmp_401),
            )
        }
    });
    __return.write(if std_chrono_year::ok(LvalueRef::bind(&raw const (*y))) {
        (text).clone()
    } else {
        {
            let mut __tmp2 = (text).clone();
            __tmp2.pop();
            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                c" is not a valid year".as_ptr(),
                (0..)
                    .position(|i| *(c" is not a valid year".as_ptr()).add(i) == 0)
                    .unwrap(),
            ));
            __tmp2.push(0);
            __tmp2
        }
    });
    return;
}
pub unsafe fn __text_263(
    __return: *mut Vec<libc::c_char>,
    day: LvalueRef<Const<std_chrono_weekday>>,
) {
    let day = day.as_ptr() as *const std_chrono_weekday;
    {
        temporary!(__tmp_402: std___format___chrono_fields = ZeroInitialization::zero_init());
        if std_chrono_weekday::ok(LvalueRef::bind(&raw const (*day))) {
            {
                temporary!(
                    __tmp_402,
                    __fields_258(&raw mut __tmp_402, LvalueRef::bind(day),)
                );
                __write_chrono_250(__return, LvalueRef::bind(&mut __tmp_402), c"%a".as_ptr())
            };
        } else {
            (__return).write({
                let mut __tmp2 = u32::format_into(
                    std_chrono_weekday::c_encoding(LvalueRef::bind(&raw const (*day))),
                    &mut std::fmt::NumBuffer::new(),
                )
                .bytes()
                .map(|__b| __b as libc::c_char)
                .chain([0])
                .collect::<Vec<_>>();
                __tmp2.pop();
                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                    c" is not a valid weekday".as_ptr(),
                    (0..)
                        .position(|i| *(c" is not a valid weekday".as_ptr()).add(i) == 0)
                        .unwrap(),
                ));
                __tmp2.push(0);
                __tmp2
            });
        }
    };
    return;
}
pub unsafe fn __text_264(
    __return: *mut Vec<libc::c_char>,
    date: LvalueRef<Const<std_chrono_month_day>>,
) {
    let date = date.as_ptr() as *const std_chrono_month_day;
    __return.write({
        temporary!(__tmp_403: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_405: std_chrono_day = ZeroInitialization::zero_init());
        temporary!(__tmp_404: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __s = {
                let mut __tmp2 = {
                    let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
                    {
                        temporary!(
                            __tmp_403 =
                                std_chrono_month_day::month(LvalueRef::bind(&raw const (*date)),)
                        );
                        __text_261(&raw mut __v, LvalueRef::bind(&mut __tmp_403))
                    };
                    __v
                };
                __tmp2.pop();
                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                    c"/".as_ptr(),
                    (0..).position(|i| *(c"/".as_ptr()).add(i) == 0).unwrap(),
                ));
                __tmp2.push(0);
                __tmp2
            };
            __s.append_chars(
                (*temporary!(__tmp_404, {
                    temporary!(
                        __tmp_405 = std_chrono_month_day::day(LvalueRef::bind(&raw const (*date)),)
                    );
                    __text_260(&raw mut __tmp_404, LvalueRef::bind(&mut __tmp_405))
                }))
                .chars(),
            );
            __s
        }
    });
    return;
}
pub unsafe fn __text_265(
    __return: *mut Vec<libc::c_char>,
    date: LvalueRef<Const<std_chrono_year_month>>,
) {
    let date = date.as_ptr() as *const std_chrono_year_month;
    __return.write({
        temporary!(__tmp_406: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_408: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_407: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __s = {
                let mut __tmp2 = {
                    let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
                    {
                        temporary!(
                            __tmp_406 =
                                std_chrono_year_month::year(LvalueRef::bind(&raw const (*date)),)
                        );
                        __text_262(&raw mut __v, LvalueRef::bind(&mut __tmp_406))
                    };
                    __v
                };
                __tmp2.pop();
                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                    c"/".as_ptr(),
                    (0..).position(|i| *(c"/".as_ptr()).add(i) == 0).unwrap(),
                ));
                __tmp2.push(0);
                __tmp2
            };
            __s.append_chars(
                (*temporary!(__tmp_407, {
                    temporary!(
                        __tmp_408 =
                            std_chrono_year_month::month(LvalueRef::bind(&raw const (*date)),)
                    );
                    __text_261(&raw mut __tmp_407, LvalueRef::bind(&mut __tmp_408))
                }))
                .chars(),
            );
            __s
        }
    });
    return;
}
pub unsafe fn __text_266(
    __return: *mut Vec<libc::c_char>,
    date: LvalueRef<Const<std_chrono_year_month_day>>,
) {
    let date = date.as_ptr() as *const std_chrono_year_month_day;
    object!(text, Vec<libc::c_char>, |text| {
        temporary!(__tmp_409: std___format___chrono_fields = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_409,
                __fields_259(&raw mut __tmp_409, LvalueRef::bind(date),)
            );
            __write_chrono_250(text, LvalueRef::bind(&mut __tmp_409), c"%F".as_ptr())
        }
    });
    __return.write(
        if std_chrono_year_month_day::ok(LvalueRef::bind(&raw const (*date))) {
            (text).clone()
        } else {
            {
                let mut __tmp2 = (text).clone();
                __tmp2.pop();
                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                    c" is not a valid date".as_ptr(),
                    (0..)
                        .position(|i| *(c" is not a valid date".as_ptr()).add(i) == 0)
                        .unwrap(),
                ));
                __tmp2.push(0);
                __tmp2
            }
        },
    );
    return;
}
pub unsafe fn __text_267(
    __return: *mut Vec<libc::c_char>,
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) {
    let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    {
        {
            temporary!(__tmp_410: std___format___chrono_fields = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_410,
                    __fields_253(&raw mut __tmp_410, LvalueRef::bind(time),)
                );
                __write_chrono_250(__return, LvalueRef::bind(&mut __tmp_410), c"%F %T".as_ptr())
            }
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __text_268(
    __return: *mut Vec<libc::c_char>,
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >>,
) {
    let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___  ;
    {
        {
            temporary!(__tmp_411: std___format___chrono_fields = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_411,
                    __fields_254(&raw mut __tmp_411, LvalueRef::bind(time),)
                );
                __write_chrono_250(__return, LvalueRef::bind(&mut __tmp_411), c"%F %T".as_ptr())
            }
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __text_269(
    __return: *mut Vec<libc::c_char>,
    time: LvalueRef<
        Const<
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
        >,
    >,
) {
    let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___  ;
    {
        {
            temporary!(__tmp_412: std___format___chrono_fields = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_412,
                    __fields_255(&raw mut __tmp_412, LvalueRef::bind(time),)
                );
                __write_chrono_250(__return, LvalueRef::bind(&mut __tmp_412), c"%F %T".as_ptr())
            }
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __text_270(
    __return: *mut Vec<libc::c_char>,
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
) {
    let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    {
        {
            temporary!(__tmp_416: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_415: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_414: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_413: std_chrono_year_month_day = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_413, std_chrono_year_month_day::constructor_3(&raw mut __tmp_413, LvalueRef::bind(temporary!(__tmp_414, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __tmp_414, LvalueRef::bind(temporary!(__tmp_415 =   { temporary!(__tmp_416 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * time ) ) , ) ); floor_110 ( LvalueRef ::bind ( & mut __tmp_416 ) , ) }   ) )) ) )) );
                __text_266(__return, LvalueRef::bind(&mut __tmp_413))
            }
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut __has_operator_271: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || ((!(false)) && (true)) });
pub static mut __has_operator_273: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __has_operator_274: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || ((!(false)) && (true)) });
pub static mut __has_operator_276: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || ((!(false)) && (true)) });
pub static mut __has_operator_277: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) || ((!(false)) && (false)) });
pub static mut __has_operator_279: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __has_operator_280: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __has_operator_281: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __has_operator_282: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __has_operator_283: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __has_operator_284: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __has_operator_285: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __has_operator_286: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __has_operator_287: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub unsafe fn operator_shl_288(
    out: LvalueRef<Stream>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    let mut text: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_text = DestroyGuard::new(&raw mut text);
    (text).set_flags((*out).flags(), !0);
    (text).set_precision((*out).precision());
    {
        temporary!(__tmp_419: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_418 = {
                std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(&raw const (*d)))
            };
            {
                (text).put(__tmp_418);
                &raw mut (text)
            }
        } as *mut Stream,)
        {
            (__tmp_417,) => {
                (*__tmp_417).put_str(&string_bytes(
                    &(*temporary!(
                        __tmp_419,
                        __unit_suffix_244(&raw mut __tmp_419, 60 as i64, 1 as i64,)
                    )),
                ));
            }
        }
    };
    return LvalueRef::bind({
        temporary!(__tmp_420: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_420 = bytes_to_string((text).contents().to_vec()))),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_289(
    out: LvalueRef<Stream>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let mut text: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_text = DestroyGuard::new(&raw mut text);
    (text).set_flags((*out).flags(), !0);
    (text).set_precision((*out).precision());
    {
        temporary!(__tmp_423: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_422 = {
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(&raw const (*d)))
            };
            {
                (text).put(__tmp_422);
                &raw mut (text)
            }
        } as *mut Stream,)
        {
            (__tmp_421,) => {
                (*__tmp_421).put_str(&string_bytes(
                    &(*temporary!(
                        __tmp_423,
                        __unit_suffix_244(&raw mut __tmp_423, 1 as i64, 1 as i64,)
                    )),
                ));
            }
        }
    };
    return LvalueRef::bind({
        temporary!(__tmp_424: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_424 = bytes_to_string((text).contents().to_vec()))),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_290(
    out: LvalueRef<Stream>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let mut text: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_text = DestroyGuard::new(&raw mut text);
    (text).set_flags((*out).flags(), !0);
    (text).set_precision((*out).precision());
    {
        temporary!(__tmp_427: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_426 = {
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                    &raw const (*d),
                ))
            };
            {
                (text).put(__tmp_426);
                &raw mut (text)
            }
        } as *mut Stream,)
        {
            (__tmp_425,) => {
                (*__tmp_425).put_str(&string_bytes(
                    &(*temporary!(
                        __tmp_427,
                        __unit_suffix_244(&raw mut __tmp_427, 1 as i64, 1000 as i64,)
                    )),
                ));
            }
        }
    };
    return LvalueRef::bind({
        temporary!(__tmp_428: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_428 = bytes_to_string((text).contents().to_vec()))),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_291(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let value =  value.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    object!(text, Vec<libc::c_char>, |text| __text_267(
        text,
        LvalueRef::bind(value),
    ));
    return LvalueRef::bind({
        temporary!(__tmp_430: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_431: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_432: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_429: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_429, {
                    temporary!(__tmp_430 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_431 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    temporary!(__tmp_432 = CxxAllocator::zero_init());
                    basic_string_construct_292(
                        &raw mut __tmp_429,
                        ParameterObject::bind(&mut __tmp_430),
                        ParameterObject::bind(&mut __tmp_431),
                        LvalueRef::bind(&mut __tmp_432),
                    )
                })),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_293(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let value =  value.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___  ;
    object!(text, Vec<libc::c_char>, |text| __text_268(
        text,
        LvalueRef::bind(value),
    ));
    return LvalueRef::bind({
        temporary!(__tmp_434: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_435: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_436: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_433: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_433, {
                    temporary!(__tmp_434 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_435 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    temporary!(__tmp_436 = CxxAllocator::zero_init());
                    basic_string_construct_292(
                        &raw mut __tmp_433,
                        ParameterObject::bind(&mut __tmp_434),
                        ParameterObject::bind(&mut __tmp_435),
                        LvalueRef::bind(&mut __tmp_436),
                    )
                })),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_294(
    out: LvalueRef<Stream>,
    value: LvalueRef<
        Const<
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
        >,
    >,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let value =  value.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___  ;
    object!(text, Vec<libc::c_char>, |text| __text_269(
        text,
        LvalueRef::bind(value),
    ));
    return LvalueRef::bind({
        temporary!(__tmp_438: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_439: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_440: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_437: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_437, {
                    temporary!(__tmp_438 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_439 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    temporary!(__tmp_440 = CxxAllocator::zero_init());
                    basic_string_construct_292(
                        &raw mut __tmp_437,
                        ParameterObject::bind(&mut __tmp_438),
                        ParameterObject::bind(&mut __tmp_439),
                        LvalueRef::bind(&mut __tmp_440),
                    )
                })),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_295(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let value =  value.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    object!(text, Vec<libc::c_char>, |text| __text_270(
        text,
        LvalueRef::bind(value),
    ));
    return LvalueRef::bind({
        temporary!(__tmp_442: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_443: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_444: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_441: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_441, {
                    temporary!(__tmp_442 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_443 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    temporary!(__tmp_444 = CxxAllocator::zero_init());
                    basic_string_construct_292(
                        &raw mut __tmp_441,
                        ParameterObject::bind(&mut __tmp_442),
                        ParameterObject::bind(&mut __tmp_443),
                        LvalueRef::bind(&mut __tmp_444),
                    )
                })),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_296(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_year_month_day>>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *const std_chrono_year_month_day;
    object!(text, Vec<libc::c_char>, |text| __text_266(
        text,
        LvalueRef::bind(value),
    ));
    return LvalueRef::bind({
        temporary!(__tmp_446: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_447: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_448: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_445: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_445, {
                    temporary!(__tmp_446 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_447 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    temporary!(__tmp_448 = CxxAllocator::zero_init());
                    basic_string_construct_292(
                        &raw mut __tmp_445,
                        ParameterObject::bind(&mut __tmp_446),
                        ParameterObject::bind(&mut __tmp_447),
                        LvalueRef::bind(&mut __tmp_448),
                    )
                })),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_297(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_year_month>>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *const std_chrono_year_month;
    object!(text, Vec<libc::c_char>, |text| __text_265(
        text,
        LvalueRef::bind(value),
    ));
    return LvalueRef::bind({
        temporary!(__tmp_450: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_451: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_452: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_449: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_449, {
                    temporary!(__tmp_450 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_451 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    temporary!(__tmp_452 = CxxAllocator::zero_init());
                    basic_string_construct_292(
                        &raw mut __tmp_449,
                        ParameterObject::bind(&mut __tmp_450),
                        ParameterObject::bind(&mut __tmp_451),
                        LvalueRef::bind(&mut __tmp_452),
                    )
                })),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_298(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_month_day>>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *const std_chrono_month_day;
    object!(text, Vec<libc::c_char>, |text| __text_264(
        text,
        LvalueRef::bind(value),
    ));
    return LvalueRef::bind({
        temporary!(__tmp_454: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_455: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_456: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_453: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_453, {
                    temporary!(__tmp_454 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_455 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    temporary!(__tmp_456 = CxxAllocator::zero_init());
                    basic_string_construct_292(
                        &raw mut __tmp_453,
                        ParameterObject::bind(&mut __tmp_454),
                        ParameterObject::bind(&mut __tmp_455),
                        LvalueRef::bind(&mut __tmp_456),
                    )
                })),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_299(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_month>>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *const std_chrono_month;
    object!(text, Vec<libc::c_char>, |text| __text_261(
        text,
        LvalueRef::bind(value),
    ));
    return LvalueRef::bind({
        temporary!(__tmp_458: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_459: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_460: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_457: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_457, {
                    temporary!(__tmp_458 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_459 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    temporary!(__tmp_460 = CxxAllocator::zero_init());
                    basic_string_construct_292(
                        &raw mut __tmp_457,
                        ParameterObject::bind(&mut __tmp_458),
                        ParameterObject::bind(&mut __tmp_459),
                        LvalueRef::bind(&mut __tmp_460),
                    )
                })),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_300(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_weekday>>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *const std_chrono_weekday;
    object!(text, Vec<libc::c_char>, |text| __text_263(
        text,
        LvalueRef::bind(value),
    ));
    return LvalueRef::bind({
        temporary!(__tmp_462: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_463: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_464: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_461: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_461, {
                    temporary!(__tmp_462 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_463 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    temporary!(__tmp_464 = CxxAllocator::zero_init());
                    basic_string_construct_292(
                        &raw mut __tmp_461,
                        ParameterObject::bind(&mut __tmp_462),
                        ParameterObject::bind(&mut __tmp_463),
                        LvalueRef::bind(&mut __tmp_464),
                    )
                })),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_301(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_year>>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *const std_chrono_year;
    object!(text, Vec<libc::c_char>, |text| __text_262(
        text,
        LvalueRef::bind(value),
    ));
    return LvalueRef::bind({
        temporary!(__tmp_466: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_467: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_468: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_465: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_465, {
                    temporary!(__tmp_466 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_467 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    temporary!(__tmp_468 = CxxAllocator::zero_init());
                    basic_string_construct_292(
                        &raw mut __tmp_465,
                        ParameterObject::bind(&mut __tmp_466),
                        ParameterObject::bind(&mut __tmp_467),
                        LvalueRef::bind(&mut __tmp_468),
                    )
                })),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_shl_302(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_day>>,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *const std_chrono_day;
    object!(text, Vec<libc::c_char>, |text| __text_260(
        text,
        LvalueRef::bind(value),
    ));
    return LvalueRef::bind({
        temporary!(__tmp_470: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_471: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_472: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_469: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                &(*temporary!(__tmp_469, {
                    temporary!(__tmp_470 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_471 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    temporary!(__tmp_472 = CxxAllocator::zero_init());
                    basic_string_construct_292(
                        &raw mut __tmp_469,
                        ParameterObject::bind(&mut __tmp_470),
                        ParameterObject::bind(&mut __tmp_471),
                        LvalueRef::bind(&mut __tmp_472),
                    )
                })),
            ));
            &mut (*out)
        })
    });
}
pub static mut none_303: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -100000_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono___parsed {
    pub year: i32,
    pub century: i32,
    pub year_of_century: i32,
    pub week_year: i32,
    pub week_year_of_century: i32,
    pub month: i32,
    pub day: i32,
    pub weekday: i32,
    pub day_of_year: i32,
    pub week_from_sunday: i32,
    pub week_from_monday: i32,
    pub week: i32,
    pub hour: i32,
    pub hour_of_half: i32,
    pub half: i32,
    pub minute: i32,
    pub second: i32,
    pub fraction: i64,
    pub days: i64,
    pub offset: i32,
    pub is_negative: bool,
}
impl std_chrono___parsed {
    pub unsafe fn has_time(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono___parsed;
        return (((*this).hour) != (-100000 as i32))
            || (((*this).hour_of_half) != (-100000 as i32))
            || (((*this).minute) != (-100000 as i32))
            || (((*this).second) != (-100000 as i32));
    }
    pub unsafe fn time(this: LvalueRef<Const<Self>>, good: LvalueRef<bool>) -> i64 {
        let this = this.as_ptr() as *const std_chrono___parsed;
        let good = good.as_ptr() as *mut bool;
        let mut hours: i32 = (*this).hour;
        if ((hours) == (-100000 as i32)) && (((*this).hour_of_half) != (-100000 as i32)) {
            hours = (((*this).hour_of_half) % (12)) + (if ((*this).half) == (1) { 12 } else { 0 });
        } else if ((hours) != (-100000 as i32))
            && (((*this).half) != (-100000 as i32))
            && ((((hours) % (12)) + (((*this).half) * (12))) != (hours))
        {
            (*good) = false;
        }
        let mut seconds: i64 = 0_i64;
        if (hours) != (-100000 as i32) {
            seconds += (hours as i64) * (3600_i64);
        }
        if ((*this).minute) != (-100000 as i32) {
            seconds += (((*this).minute) * (60)) as i64;
        }
        if ((*this).second) != (-100000 as i32) {
            seconds += (*this).second as i64;
        }
        return seconds;
    }
    pub unsafe fn get_year(this: LvalueRef<Const<Self>>, good: LvalueRef<bool>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono___parsed;
        let good = good.as_ptr() as *mut bool;
        let mut value: i32 = (*this).year;
        if ((value) == (-100000 as i32)) && (((*this).year_of_century) != (-100000 as i32)) {
            value = if ((*this).century) != (-100000 as i32) {
                (((*this).century) * (100)) + ((*this).year_of_century)
            } else {
                ((*this).year_of_century)
                    + (if ((*this).year_of_century) < (69) {
                        2000
                    } else {
                        1900
                    })
            };
        } else if ((value) == (-100000 as i32)) && (((*this).century) != (-100000 as i32)) {
            value = ((*this).century) * (100);
        } else if ((value) != (-100000 as i32))
            && ((((*this).year_of_century) != (-100000 as i32))
                && (((((value) % (100)) + (100)) % (100)) != ((*this).year_of_century)))
        {
            (*good) = false;
        }
        if (value) == (-100000 as i32) {
            (*good) = false;
            return {
                let mut __v: std_chrono_year = ZeroInitialization::zero_init();
                std_chrono_year::constructor_2(&raw mut __v, 0);
                __v
            };
        }
        return {
            let mut __v: std_chrono_year = ZeroInitialization::zero_init();
            std_chrono_year::constructor_2(&raw mut __v, value);
            __v
        };
    }    pub unsafe fn date ( this: LvalueRef<Const<Self>> , good: LvalueRef<bool >, ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.as_ptr() as *const std_chrono___parsed;
        let good = good.as_ptr() as *mut bool;
        object!(result, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_1());
        if (((*this).week_year) != (-100000 as i32))
            || ((((*this).week) != (-100000 as i32))
                && (((*this).week_year_of_century) != (-100000 as i32)))
        {
            let iso_year: i32 = if ((*this).week_year) != (-100000 as i32) {
                (*this).week_year
            } else {
                ((*this).week_year_of_century)
                    + (if ((*this).week_year_of_century) < (69) {
                        2000
                    } else {
                        1900
                    })
            };
            if (((*this).week) == (-100000 as i32)) || (((*this).weekday) == (-100000 as i32)) {
                (*good) = false;
                return result;
            }
            let first : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_475: std_chrono_year = ZeroInitialization::zero_init());temporary!(__tmp_474: std_chrono_year_month = ZeroInitialization::zero_init());temporary!(__tmp_473: std_chrono_year_month_day = ZeroInitialization::zero_init());std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_473 =   { temporary!(__tmp_474 =   { temporary!(__tmp_475, std_chrono_year::constructor_2(&raw mut __tmp_475, iso_year ) ); operator_div_219 ( LvalueRef ::bind ( & mut __tmp_475 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut January_229)) ) , ) }   ); operator_div_221 ( LvalueRef ::bind ( & mut __tmp_474 ) , 4 , ) }   ) ) ) ) , ) } ;
            object!(
                start,
                std_chrono_weekday::constructor_3(LvalueRef::bind(&first))
            );
            {
                temporary!(__tmp_478: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
                temporary!(__tmp_477: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
                temporary!(__tmp_480: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_479: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
                temporary!(__tmp_476: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
                temporary!(__tmp_482: std_chrono_weekday = ZeroInitialization::zero_init());
                temporary!(__tmp_481: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
                result = {
                    temporary!(
                        __tmp_476 = {
                            temporary!(
                                __tmp_477 = {
                                    let _t: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & first ;
                                    temporary!(
                                        __tmp_478 = {
                                            let _a: *const std_chrono_weekday = &start;
                                            operator_sub_202(
                                                LvalueRef::bind(_a),
                                                LvalueRef::bind(
                                                    &(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Monday_231,
                                                    )),
                                                ),
                                            )
                                        }
                                    );
                                    operator_sub_119(
                                        LvalueRef::bind(_t),
                                        LvalueRef::bind(&mut __tmp_478),
                                    )
                                }
                            );
                            temporary!(
                                __tmp_479,
                                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                                    &raw mut __tmp_479,
                                    LvalueRef::bind(temporary!(
                                        __tmp_480 = (((*this).week) - (1)) * (7)
                                    ))
                                )
                            );
                            operator_add_116(
                                LvalueRef::bind(&mut __tmp_477),
                                LvalueRef::bind(&mut __tmp_479),
                            )
                        }
                    );
                    temporary!(
                        __tmp_481 = {
                            temporary!(
                                __tmp_482,
                                std_chrono_weekday::constructor_2(
                                    &raw mut __tmp_482,
                                    (*this).weekday as u32
                                )
                            );
                            operator_sub_202(
                                LvalueRef::bind(&mut __tmp_482),
                                LvalueRef::bind(
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut Monday_231)),
                                ),
                            )
                        }
                    );
                    operator_add_116(
                        LvalueRef::bind(&mut __tmp_476),
                        LvalueRef::bind(&mut __tmp_481),
                    )
                }
            };
            return result;
        }
        let y: std_chrono_year =
            std_chrono___parsed::get_year(LvalueRef::bind(this), LvalueRef::bind(good));
        if !(*good) {
            return result;
        }
        if (((*this).month) != (-100000 as i32)) && (((*this).day) != (-100000 as i32)) {
            object!(ymd, std_chrono_year_month_day, |ymd| {
                temporary!(__tmp_483: std_chrono_month = ZeroInitialization::zero_init());
                temporary!(__tmp_484: std_chrono_day = ZeroInitialization::zero_init());
                std_chrono_year_month_day::constructor_2(
                    ymd,
                    LvalueRef::bind(&y),
                    LvalueRef::bind(temporary!(
                        __tmp_483,
                        std_chrono_month::constructor_2(&raw mut __tmp_483, (*this).month as u32)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_484,
                        std_chrono_day::constructor_2(&raw mut __tmp_484, (*this).day as u32)
                    )),
                )
            });
            if !(std_chrono_year_month_day::ok(LvalueRef::bind(&raw const ymd))) {
                (*good) = false;
                return result;
            }
            result = std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const ymd ) , ) ;
        } else if ((*this).day_of_year) != (-100000 as i32) {
            if (((*this).day_of_year) < (1))
                || (((*this).day_of_year)
                    > (if std_chrono_year::is_leap(LvalueRef::bind(&raw const y)) {
                        366
                    } else {
                        365
                    }))
            {
                (*good) = false;
                return result;
            }
            {
                temporary!(__tmp_487: std_chrono_year_month = ZeroInitialization::zero_init());
                temporary!(__tmp_486: std_chrono_year_month_day = ZeroInitialization::zero_init());
                temporary!(__tmp_485: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
                temporary!(__tmp_489: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_488: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
                result = {
                    temporary!(__tmp_485 = std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_486 =   { temporary!(__tmp_487 =   { let _a: *const std_chrono_year  = & y ; operator_div_219 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut January_229)) ) , ) }   ); operator_div_221 ( LvalueRef ::bind ( & mut __tmp_487 ) , 1 , ) }   ) ) ) ) , ) );
                    temporary!(
                        __tmp_488,
                        std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                            &raw mut __tmp_488,
                            LvalueRef::bind(temporary!(__tmp_489 = ((*this).day_of_year) - (1)))
                        )
                    );
                    operator_add_116(
                        LvalueRef::bind(&mut __tmp_485),
                        LvalueRef::bind(&mut __tmp_488),
                    )
                }
            };
        } else if (((*this).weekday) != (-100000 as i32))
            && ((((*this).week_from_sunday) != (-100000 as i32))
                || (((*this).week_from_monday) != (-100000 as i32)))
        {
            let sunday: bool = ((*this).week_from_sunday) != (-100000 as i32);
            let start: std_chrono_weekday = if sunday {
                *std::cell::LazyCell::force_mut(&mut *&raw mut Sunday_230)
            } else {
                *std::cell::LazyCell::force_mut(&mut *&raw mut Monday_231)
            };
            let first : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_491: std_chrono_year_month = ZeroInitialization::zero_init());temporary!(__tmp_492: std_chrono_weekday_indexed = ZeroInitialization::zero_init());temporary!(__tmp_490: std_chrono_year_month_weekday = ZeroInitialization::zero_init());std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_490 =   { temporary!(__tmp_491 =   { let _a: *const std_chrono_year  = & y ; operator_div_219 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut January_229)) ) , ) }   ); temporary!(__tmp_492 = std_chrono_weekday :: operator_index_15 ( LvalueRef::bind(&raw const start ) , 1_u32 , ) ); operator_div_222 ( LvalueRef ::bind ( & mut __tmp_491 ) , LvalueRef ::bind ( & mut __tmp_492 ) , ) }   ) ) ) ) , ) } ;
            {
                temporary!(__tmp_495: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_494: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
                temporary!(__tmp_493: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
                temporary!(__tmp_497: std_chrono_weekday = ZeroInitialization::zero_init());
                temporary!(__tmp_496: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
                result = {
                    temporary!(
                        __tmp_493 = {
                            let _t: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & first ;
                            temporary!(
                                __tmp_494,
                                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                                    &raw mut __tmp_494,
                                    LvalueRef::bind(temporary!(
                                        __tmp_495 = ((if sunday {
                                            (*this).week_from_sunday
                                        } else {
                                            (*this).week_from_monday
                                        }) - (1))
                                            * (7)
                                    ))
                                )
                            );
                            operator_add_116(LvalueRef::bind(_t), LvalueRef::bind(&mut __tmp_494))
                        }
                    );
                    temporary!(
                        __tmp_496 = {
                            temporary!(
                                __tmp_497,
                                std_chrono_weekday::constructor_2(
                                    &raw mut __tmp_497,
                                    (*this).weekday as u32
                                )
                            );
                            operator_sub_202(
                                LvalueRef::bind(&mut __tmp_497),
                                LvalueRef::bind(&start),
                            )
                        }
                    );
                    operator_add_116(
                        LvalueRef::bind(&mut __tmp_493),
                        LvalueRef::bind(&mut __tmp_496),
                    )
                }
            };
            if {
                temporary!(__tmp_499: std_chrono_year_month_day = ZeroInitialization::zero_init());
                temporary!(__tmp_498: std_chrono_year = ZeroInitialization::zero_init());
                !(std_chrono_year::operator_eq(
                    LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_498 = std_chrono_year_month_day::year(LvalueRef::bind(
                                &(*(temporary!(
                                    __tmp_499,
                                    std_chrono_year_month_day::constructor_3(
                                        &raw mut __tmp_499,
                                        LvalueRef::bind(&result)
                                    )
                                )))
                            ),)
                        ))),
                    ),
                    LvalueRef::bind(&y),
                ))
            } {
                (*good) = false;
            }
        } else {
            (*good) = false;
        }
        return result;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_chrono___parsed {
    fn default() -> Self {
        unsafe {
            std_chrono___parsed {
                year: (-100000 as i32),
                century: (-100000 as i32),
                year_of_century: (-100000 as i32),
                week_year: (-100000 as i32),
                week_year_of_century: (-100000 as i32),
                month: (-100000 as i32),
                day: (-100000 as i32),
                weekday: (-100000 as i32),
                day_of_year: (-100000 as i32),
                week_from_sunday: (-100000 as i32),
                week_from_monday: (-100000 as i32),
                week: (-100000 as i32),
                hour: (-100000 as i32),
                hour_of_half: (-100000 as i32),
                half: (-100000 as i32),
                minute: (-100000 as i32),
                second: (-100000 as i32),
                fraction: 0_i64,
                days: ((-100000 as i32) as i64),
                offset: (-100000 as i32),
                is_negative: false,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono___time_reader_char__std_char_traits_char__ {
    in__: *mut Stream,
    parsed_: *mut std_chrono___parsed,
    name_: *mut Vec<libc::c_char>,
    digits_: u32,
    good_: bool,
}
impl std_chrono___time_reader_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        in_: LvalueRef<Stream>,
        parsed: LvalueRef<std_chrono___parsed>,
        name: LvalueRef<Vec<libc::c_char>>,
        mut digits: u32,
    ) {
        let in_ = in_.as_ptr() as *mut Stream;
        let parsed = parsed.as_ptr() as *mut std_chrono___parsed;
        let name = name.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).in__).write(in_);
        (&raw mut (*this).parsed_).write(parsed);
        (&raw mut (*this).name_).write(name);
        (&raw mut (*this).digits_).write(digits);
        (&raw mut (*this).good_).write(true);
    }
    pub unsafe fn read(this: LvalueRef<Self>, mut format: *const libc::c_char) -> bool {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        'loop_: while (((*format) as i32) != ((0 as libc::c_char) as i32)) && ((*this).good_) {
            let c: libc::c_char = *format;
            format.prefix_inc();
            if (c as i32) == (('%' as libc::c_char) as i32) {
                let mut width: i32 = 0;
                let mut has_width: bool = false;
                let mut modifier: libc::c_char = 0 as libc::c_char;
                'loop_: while (((*format) as i32) >= (('0' as libc::c_char) as i32))
                    && (((*format) as i32) <= (('9' as libc::c_char) as i32))
                {
                    width =
                        ((width) * (10)) + (((*format) as i32) - (('0' as libc::c_char) as i32));
                    has_width = true;
                    format.prefix_inc();
                }
                if (((*format) as i32) == (('E' as libc::c_char) as i32))
                    || (((*format) as i32) == (('O' as libc::c_char) as i32))
                {
                    modifier = (*format) as libc::c_char;
                    format.prefix_inc();
                }
                if ((*format) as i32) == ((0 as libc::c_char) as i32) {
                    return false;
                }
                std_chrono___time_reader_char__std_char_traits_char__::convert(
                    LvalueRef::bind(this),
                    (*format) as libc::c_char,
                    modifier,
                    if has_width { width } else { 0 },
                );
                format.prefix_inc();
            } else if std_chrono___time_reader_char__std_char_traits_char__::is_space(c) {
                std_chrono___time_reader_char__std_char_traits_char__::skip_spaces(
                    LvalueRef::bind(this),
                );
            } else if (!(std_chrono___time_reader_char__std_char_traits_char__::at_end(
                LvalueRef::bind(this),
            ))) && ((std_chrono___time_reader_char__std_char_traits_char__::peek(
                LvalueRef::bind(this),
            ) as i32)
                == (c as i32))
            {
                (*(*this).in__).get();
            } else {
                (*this).good_ = false;
            }
        }
        return (*this).good_;
    }
    unsafe fn is_space(mut c: libc::c_char) -> bool {
        return ((c as i32) == ((' ' as libc::c_char) as i32))
            || (((c as i32) >= (('\t' as libc::c_char) as i32))
                && ((c as i32) <= (('\r' as libc::c_char) as i32)));
    }
    unsafe fn at_end(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        return {
            temporary!(__tmp_500: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_501: i32 = ZeroInitialization::zero_init());
            (!((*(*this).in__).is_good()))
                || ({
                    temporary!(__tmp_500 = (*(*this).in__).peek());
                    temporary!(__tmp_501 = char_traits_eof_304() as i32);
                    char_traits_eq_int_type_305(
                        LvalueRef::bind(&mut __tmp_500),
                        LvalueRef::bind(&mut __tmp_501),
                    )
                })
        };
    }
    unsafe fn peek(this: LvalueRef<Self>) -> libc::c_char {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        return {
            temporary!(__tmp_502: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_502 = (*(*this).in__).peek());
                char_traits_to_char_type_306(LvalueRef::bind(&mut __tmp_502))
            }) as libc::c_char
        };
    }
    unsafe fn skip_spaces(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        'loop_: while (!(std_chrono___time_reader_char__std_char_traits_char__::at_end(
            LvalueRef::bind(this),
        ))) && (std_chrono___time_reader_char__std_char_traits_char__::is_space(
            std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(this)),
        )) {
            (*(*this).in__).get();
        }
    }
    unsafe fn digit(this: LvalueRef<Self>, value: LvalueRef<i32>) -> bool {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        let value = value.as_ptr() as *mut i32;
        if (std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(this)))
            || ((std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(this))
                as i32)
                < (('0' as libc::c_char) as i32))
            || ((std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(this))
                as i32)
                > (('9' as libc::c_char) as i32))
        {
            return false;
        }
        (*value) =
            (std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(this))
                as i32)
                - (('0' as libc::c_char) as i32);
        (*(*this).in__).get();
        return true;
    }
    unsafe fn number(
        this: LvalueRef<Self>,
        to: LvalueRef<i32>,
        mut width: i32,
        mut min: i32,
        mut max: i32,
        mut is_signed: bool,
    ) {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        let to = to.as_ptr() as *mut i32;
        let mut value: i64 = 0_i64;
        let mut count: i32 = 0;
        let mut negative: bool = false;
        if (is_signed)
            && (!(std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                this,
            ))))
            && (((std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(this))
                as i32)
                == (('-' as libc::c_char) as i32))
                || ((std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this,
                )) as i32)
                    == (('+' as libc::c_char) as i32)))
        {
            negative =
                (std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(this))
                    as i32)
                    == (('-' as libc::c_char) as i32);
            (*(*this).in__).get();
            width.prefix_dec();
        }
        {
            let mut next: i32 = 0;
            'loop_: while ((count) < (width))
                && (std_chrono___time_reader_char__std_char_traits_char__::digit(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&mut next),
                ))
            {
                'for_body: {
                    value = ((value) * (10_i64)) + (next as i64);
                }
                count.prefix_inc();
            }
        }
        value = if negative { -value } else { value };
        if ((count) == (0)) || ((value) < (min as i64)) || ((value) > (max as i64)) {
            (*this).good_ = false;
        } else {
            (*to) = value as i32;
        }
    }
    unsafe fn expect(this: LvalueRef<Self>, mut c: libc::c_char) {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        if (std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(this)))
            || ((std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(this))
                as i32)
                != (c as i32))
        {
            (*this).good_ = false;
        } else {
            (*(*this).in__).get();
        }
    }
    unsafe fn lower(mut c: libc::c_char) -> libc::c_char {
        return if ((c as i32) >= (('A' as libc::c_char) as i32))
            && ((c as i32) <= (('Z' as libc::c_char) as i32))
        {
            (((c as i32) - (('A' as libc::c_char) as i32)) + (('a' as libc::c_char) as i32))
                as libc::c_char
        } else {
            c as libc::c_char
        };
    }
    unsafe fn expect_letter(this: LvalueRef<Self>, mut c: libc::c_char) {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        if (std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(this)))
            || ((std_chrono___time_reader_char__std_char_traits_char__::lower(
                std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(this)),
            ) as i32)
                != (c as i32))
        {
            (*this).good_ = false;
        } else {
            (*(*this).in__).get();
        }
    }
    unsafe fn offset(this: LvalueRef<Self>, mut with_colon: bool) {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        let mut sign: i32 = 1;
        if (!(std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(this))))
            && (((std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(this))
                as i32)
                == (('-' as libc::c_char) as i32))
                || ((std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this,
                )) as i32)
                    == (('+' as libc::c_char) as i32)))
        {
            sign = if (std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                this,
            )) as i32)
                == (('-' as libc::c_char) as i32)
            {
                -1_i32
            } else {
                1
            };
            (*(*this).in__).get();
        }
        let mut hours: i32 = 0;
        let mut minutes: i32 = 0;
        if with_colon {
            std_chrono___time_reader_char__std_char_traits_char__::number(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut hours),
                2,
                0,
                99,
                false,
            );
            if ((*this).good_)
                && (!(std_chrono___time_reader_char__std_char_traits_char__::at_end(
                    LvalueRef::bind(this),
                )))
                && ((std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this,
                )) as i32)
                    == ((':' as libc::c_char) as i32))
            {
                (*(*this).in__).get();
                std_chrono___time_reader_char__std_char_traits_char__::number(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&mut minutes),
                    2,
                    0,
                    59,
                    false,
                );
            }
        } else {
            let mut ones: i32 = 0;
            if (!(std_chrono___time_reader_char__std_char_traits_char__::digit(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut hours),
            ))) || (!(std_chrono___time_reader_char__std_char_traits_char__::digit(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut ones),
            ))) {
                (*this).good_ = false;
                return;
            }
            hours = ((hours) * (10)) + (ones);
            if (!(std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                this,
            )))) && ((std_chrono___time_reader_char__std_char_traits_char__::peek(
                LvalueRef::bind(this),
            ) as i32)
                >= (('0' as libc::c_char) as i32))
                && ((std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this,
                )) as i32)
                    <= (('9' as libc::c_char) as i32))
            {
                std_chrono___time_reader_char__std_char_traits_char__::number(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&mut minutes),
                    2,
                    0,
                    59,
                    false,
                );
            }
        }
        if (*this).good_ {
            (*(*this).parsed_).offset = (sign) * (((hours) * (60)) + (minutes));
        }
    }
    unsafe fn seconds(this: LvalueRef<Self>, mut width: i32, mut modifier: libc::c_char) {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        {
            temporary!(__tmp_503: i32 = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _to: *mut i32 = &mut (*(*this).parsed_).second;
                std_chrono___time_reader_char__std_char_traits_char__::number(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(_to),
                    if width != 0 {
                        {
                            temporary!(__tmp_503 = 2);
                            *{
                                let __a: *const _ = &mut width;
                                let __b: *const _ = &mut __tmp_503;
                                if LessThanComparable::is_less(
                                    __b.bind_lvalue_const(),
                                    __a.bind_lvalue_const(),
                                ) {
                                    __b
                                } else {
                                    __a
                                }
                            }
                        }
                    } else {
                        2
                    },
                    0,
                    60,
                    false,
                )
            }
        };
        if (!((*this).good_))
            || (((*this).digits_) == (0_u32))
            || ((modifier as i32) == (('O' as libc::c_char) as i32))
            || (std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                this,
            )))
            || (((std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(this))
                as i32)
                != (('.' as libc::c_char) as i32))
                && ((std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this,
                )) as i32)
                    != ((',' as libc::c_char) as i32)))
        {
            return;
        }
        (*(*this).in__).get();
        let mut fraction: i64 = 0_i64;
        let mut count: u32 = 0_u32;
        {
            let mut next: i32 = 0;
            'loop_: while ((count) < ((*this).digits_))
                && (std_chrono___time_reader_char__std_char_traits_char__::digit(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&mut next),
                ))
            {
                'for_body: {
                    fraction = ((fraction) * (10_i64)) + (next as i64);
                }
                count.prefix_inc();
            }
        }
        if (count) == (0_u32) {
            (*this).good_ = false;
        }
        'loop_: while (count) < ((*this).digits_) {
            'for_body: {
                fraction *= 10_i64;
            }
            count.prefix_inc();
        }
        (*(*this).parsed_).fraction = fraction;
    }
    unsafe fn all(this: LvalueRef<Self>, mut format: *const libc::c_char) {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        'loop_: while (((*format) as i32) != (('\0' as libc::c_char) as i32)) && ((*this).good_) {
            'for_body: {
                if ((*format) as i32) == (('%' as libc::c_char) as i32) {
                    format.prefix_inc();
                    std_chrono___time_reader_char__std_char_traits_char__::convert(
                        LvalueRef::bind(this),
                        *format,
                        0 as libc::c_char,
                        0,
                    );
                } else if ((*format) as i32) == ((' ' as libc::c_char) as i32) {
                    std_chrono___time_reader_char__std_char_traits_char__::skip_spaces(
                        LvalueRef::bind(this),
                    );
                } else {
                    std_chrono___time_reader_char__std_char_traits_char__::expect(
                        LvalueRef::bind(this),
                        *format,
                    );
                }
            }
            format.prefix_inc();
        }
    }
    unsafe fn convert(
        this: LvalueRef<Self>,
        mut letter: libc::c_char,
        mut modifier: libc::c_char,
        mut width: i32,
    ) {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        switch!(match letter as i32 {
            __v if __v == (('a' as libc::c_char) as i32)
                || __v == (('A' as libc::c_char) as i32) =>
            {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).weekday;
                    std_chrono___time_reader_char__std_char_traits_char__::word_11_const_char_ptr_ptr__unsigned_int_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( _to ) , 7 , Some(__weekday_name_245 as unsafe fn(u32 ,) -> *const libc::c_char ) , )
                };
                break;
            }
            __v if __v == (('b' as libc::c_char) as i32)
                || __v == (('B' as libc::c_char) as i32)
                || __v == (('h' as libc::c_char) as i32) =>
            {
                {
                    let __object = this;
                    let _to: *mut i32 = &mut (*(*this).parsed_).month;
                    std_chrono___time_reader_char__std_char_traits_char__::word_11_class__lambda_at_bits_cpp2rust_chrono_parse_h_340_12_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( _to ) , 12 , FnPtr::<fn(u32 ,) -> *const libc::c_char >::new ( | mut i : u32 , | -> *const libc::c_char { unsafe { return __month_name_246 ( ( i ) . wrapping_add ( 1_u32 ) , ) ;
} } ) , )
                };
                if (*this).good_ {
                    (*(*this).parsed_).month.prefix_inc();
                }
                break;
            }
            __v if __v == (('c' as libc::c_char) as i32) => {
                std_chrono___time_reader_char__std_char_traits_char__::all(
                    LvalueRef::bind(this),
                    c"%a %b %e %T %Y".as_ptr(),
                );
                break;
            }
            __v if __v == (('C' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).century;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 2 },
                        -99_i32,
                        99,
                        true,
                    )
                };
                break;
            }
            __v if __v == (('d' as libc::c_char) as i32)
                || __v == (('e' as libc::c_char) as i32) =>
            {
                if (letter as i32) == (('e' as libc::c_char) as i32) {
                    std_chrono___time_reader_char__std_char_traits_char__::skip_spaces(
                        LvalueRef::bind(this),
                    );
                }
                ({
                    let _to: *mut i32 = &mut (*(*this).parsed_).day;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 2 },
                        1,
                        31,
                        false,
                    )
                });
                break;
            }
            __v if __v == (('D' as libc::c_char) as i32)
                || __v == (('x' as libc::c_char) as i32) =>
            {
                std_chrono___time_reader_char__std_char_traits_char__::all(
                    LvalueRef::bind(this),
                    c"%m/%d/%y".as_ptr(),
                );
                break;
            }
            __v if __v == (('F' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).year;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 4 },
                        -32767_i32,
                        32767,
                        true,
                    )
                };
                if (*this).good_ {
                    std_chrono___time_reader_char__std_char_traits_char__::all(
                        LvalueRef::bind(this),
                        c"-%m-%d".as_ptr(),
                    );
                }
                break;
            }
            __v if __v == (('g' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).week_year_of_century;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 2 },
                        0,
                        99,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('G' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).week_year;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 4 },
                        -32767_i32,
                        32767,
                        true,
                    )
                };
                break;
            }
            __v if __v == (('H' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).hour;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 2 },
                        0,
                        23,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('I' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).hour_of_half;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 2 },
                        1,
                        12,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('j' as libc::c_char) as i32) => {
                {
                    let mut value: i32 = 0;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(&mut value),
                        if width != 0 { width } else { 3 },
                        0,
                        999999999,
                        false,
                    );
                    (*(*this).parsed_).day_of_year = value;
                    (*(*this).parsed_).days = value as i64;
                    break;
                }
            }
            __v if __v == (('m' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).month;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 2 },
                        1,
                        12,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('M' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).minute;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 2 },
                        0,
                        59,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('n' as libc::c_char) as i32) => {
                if (std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                    this,
                ))) || (!(std_chrono___time_reader_char__std_char_traits_char__::is_space(
                    std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                        this,
                    )),
                ))) {
                    (*this).good_ = false;
                } else {
                    (*(*this).in__).get();
                }
                break;
            }
            __v if __v == (('p' as libc::c_char) as i32) => {
                {
                    let mut half: libc::c_char =
                        if std_chrono___time_reader_char__std_char_traits_char__::at_end(
                            LvalueRef::bind(this),
                        ) {
                            '\0' as libc::c_char
                        } else {
                            std_chrono___time_reader_char__std_char_traits_char__::lower(
                                std_chrono___time_reader_char__std_char_traits_char__::peek(
                                    LvalueRef::bind(this),
                                ),
                            )
                        };
                    if ((half as i32) != (('a' as libc::c_char) as i32))
                        && ((half as i32) != (('p' as libc::c_char) as i32))
                    {
                        (*this).good_ = false;
                        break;
                    }
                    (*(*this).in__).get();
                    std_chrono___time_reader_char__std_char_traits_char__::expect_letter(
                        LvalueRef::bind(this),
                        'm' as libc::c_char,
                    );
                    (*(*this).parsed_).half = if (half as i32) == (('p' as libc::c_char) as i32) {
                        1
                    } else {
                        0
                    };
                    break;
                }
            }
            __v if __v == (('r' as libc::c_char) as i32) => {
                std_chrono___time_reader_char__std_char_traits_char__::all(
                    LvalueRef::bind(this),
                    c"%I:%M:%S %p".as_ptr(),
                );
                break;
            }
            __v if __v == (('R' as libc::c_char) as i32) => {
                std_chrono___time_reader_char__std_char_traits_char__::all(
                    LvalueRef::bind(this),
                    c"%H:%M".as_ptr(),
                );
                break;
            }
            __v if __v == (('S' as libc::c_char) as i32) => {
                std_chrono___time_reader_char__std_char_traits_char__::seconds(
                    LvalueRef::bind(this),
                    width,
                    modifier,
                );
                break;
            }
            __v if __v == (('t' as libc::c_char) as i32) => {
                if (!(std_chrono___time_reader_char__std_char_traits_char__::at_end(
                    LvalueRef::bind(this),
                ))) && (std_chrono___time_reader_char__std_char_traits_char__::is_space(
                    std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                        this,
                    )),
                )) {
                    (*(*this).in__).get();
                }
                break;
            }
            __v if __v == (('T' as libc::c_char) as i32)
                || __v == (('X' as libc::c_char) as i32) =>
            {
                std_chrono___time_reader_char__std_char_traits_char__::all(
                    LvalueRef::bind(this),
                    c"%H:%M:%S".as_ptr(),
                );
                break;
            }
            __v if __v == (('u' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).weekday;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 1 },
                        1,
                        7,
                        false,
                    )
                };
                if (*this).good_ {
                    (*(*this).parsed_).weekday %= 7;
                }
                break;
            }
            __v if __v == (('w' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).weekday;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 1 },
                        0,
                        6,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('U' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).week_from_sunday;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 2 },
                        0,
                        53,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('V' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).week;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 2 },
                        1,
                        53,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('W' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).week_from_monday;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 2 },
                        0,
                        53,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('y' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).year_of_century;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 2 },
                        0,
                        99,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('Y' as libc::c_char) as i32) => {
                {
                    let _to: *mut i32 = &mut (*(*this).parsed_).year;
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this),
                        LvalueRef::bind(_to),
                        if width != 0 { width } else { 4 },
                        -32767_i32,
                        32767,
                        true,
                    )
                };
                break;
            }
            __v if __v == (('z' as libc::c_char) as i32) => {
                std_chrono___time_reader_char__std_char_traits_char__::offset(
                    LvalueRef::bind(this),
                    (modifier as i32) != (0),
                );
                break;
            }
            __v if __v == (('Z' as libc::c_char) as i32) => {
                {
                    (*(*this).name_).clear();
                    (*(*this).name_).push(0)
                };
                'loop_: while (!(std_chrono___time_reader_char__std_char_traits_char__::at_end(
                    LvalueRef::bind(this),
                )))
                    && ((((std_chrono___time_reader_char__std_char_traits_char__::lower(
                        std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this),
                        ),
                    ) as i32)
                        >= (('a' as libc::c_char) as i32))
                        && ((std_chrono___time_reader_char__std_char_traits_char__::lower(
                            std_chrono___time_reader_char__std_char_traits_char__::peek(
                                LvalueRef::bind(this),
                            ),
                        ) as i32)
                            <= (('z' as libc::c_char) as i32)))
                        || (((std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this),
                        ) as i32)
                            >= (('0' as libc::c_char) as i32))
                            && ((std_chrono___time_reader_char__std_char_traits_char__::peek(
                                LvalueRef::bind(this),
                            ) as i32)
                                <= (('9' as libc::c_char) as i32)))
                        || ((std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this),
                        ) as i32)
                            == (('_' as libc::c_char) as i32))
                        || ((std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this),
                        ) as i32)
                            == (('/' as libc::c_char) as i32))
                        || ((std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this),
                        ) as i32)
                            == (('+' as libc::c_char) as i32))
                        || ((std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this),
                        ) as i32)
                            == (('-' as libc::c_char) as i32)))
                {
                    {
                        let mut __tmp_504 = {
                            std_chrono___time_reader_char__std_char_traits_char__::peek(
                                LvalueRef::bind(this),
                            )
                        };
                        (*(*this).name_).append_chars(&[__tmp_504]);
                    };
                    (*(*this).in__).get();
                }
                (*this).good_ = !((*(*this).name_).len() <= 1);
                break;
            }
            __v if __v == (('%' as libc::c_char) as i32) => {
                std_chrono___time_reader_char__std_char_traits_char__::expect(
                    LvalueRef::bind(this),
                    '%' as libc::c_char,
                );
                break;
            }
            _ => {
                (*this).good_ = false;
            }
        });
    }
    unsafe fn word_11_const_char_ptr_ptr__unsigned_int_(
        this: LvalueRef<Self>,
        to: LvalueRef<i32>,
        mut count: i32,
        mut get: Option<unsafe fn(u32) -> *const libc::c_char>,
    ) {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        let to = to.as_ptr() as *mut i32;
        let mut read: Vec<libc::c_char> = vec![0];
        let _dtor_read = DestroyGuard::new(&raw mut read);
        'loop_: while (((read).len() - 1) < (3_usize))
            && (!(std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                this,
            ))))
        {
            {
                let mut __tmp_505 = {
                    std_chrono___time_reader_char__std_char_traits_char__::lower(
                        std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this),
                        ),
                    )
                };
                (read).append_chars(&[__tmp_505]);
            };
            (*(*this).in__).get();
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (count) {
                'for_body: {
                    object!(
                        name,
                        std_basic_string_view_char__std_char_traits_char__::constructor_4((get)
                            .unwrap()(
                            i as u32,
                        ))
                    );
                    let mut same: bool = ((read).len() - 1) == (3_usize);
                    {
                        let mut n: usize = 0_usize;
                        'loop_: while (same) && ((n) < (3_usize)) {
                            'for_body: {
                                same =   (   std_chrono___time_reader_char__std_char_traits_char__::lower (   * ((std_basic_string_view_char__std_char_traits_char__ :: operator_index ( LvalueRef::bind(&raw const name ) , n , ) ).as_ptr() as *const libc::c_char )   , ) as i32   ) == (   read [   n   ] as i32   )   ;
                            }
                            n.prefix_inc();
                        }
                    }
                    if !(same) {
                        break 'for_body;
                    }
                    (*to) = i;
                    if (   ( std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(&raw const name ) , ) ) == ( 3_usize )   ) || ( std_chrono___time_reader_char__std_char_traits_char__::at_end ( LvalueRef::bind(this ) , ) ) || (   (   std_chrono___time_reader_char__std_char_traits_char__::lower ( std_chrono___time_reader_char__std_char_traits_char__::peek ( LvalueRef::bind(this ) , ) , ) as i32   ) != (   ( * ((std_basic_string_view_char__std_char_traits_char__ :: operator_index ( LvalueRef::bind(&raw const name ) , 3_usize , ) ).as_ptr() as *const libc::c_char ) ) as i32   )   ) { ;
return ;
;
}
                    {
                        let mut n: usize = 3_usize;
                        'loop_: while (n)
                            < (std_basic_string_view_char__std_char_traits_char__::size(
                                LvalueRef::bind(&raw const name),
                            ))
                        {
                            'for_body: {
                                std_chrono___time_reader_char__std_char_traits_char__::expect_letter ( LvalueRef::bind(this ) ,   * ((std_basic_string_view_char__std_char_traits_char__ :: operator_index ( LvalueRef::bind(&raw const name ) , n , ) ).as_ptr() as *const libc::c_char )   , ) ;
                            }
                            n.prefix_inc();
                        }
                    };
                    return;
                }
                i.prefix_inc();
            }
        }
        (*this).good_ = false;
    }
    unsafe fn word_11_class__lambda_at_bits_cpp2rust_chrono_parse_h_340_12_(
        this: LvalueRef<Self>,
        to: LvalueRef<i32>,
        mut count: i32,
        mut get: FnPtr<fn(u32) -> *const libc::c_char>,
    ) {
        let this = this.as_ptr() as *mut std_chrono___time_reader_char__std_char_traits_char__;
        let to = to.as_ptr() as *mut i32;
        let mut read: Vec<libc::c_char> = vec![0];
        let _dtor_read = DestroyGuard::new(&raw mut read);
        'loop_: while (((read).len() - 1) < (3_usize))
            && (!(std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                this,
            ))))
        {
            {
                let mut __tmp_506 = {
                    std_chrono___time_reader_char__std_char_traits_char__::lower(
                        std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this),
                        ),
                    )
                };
                (read).append_chars(&[__tmp_506]);
            };
            (*(*this).in__).get();
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (count) {
                'for_body: {
                    object!(
                        name,
                        std_basic_string_view_char__std_char_traits_char__::constructor_4(
                            get.call(i as u32,)
                        )
                    );
                    let mut same: bool = ((read).len() - 1) == (3_usize);
                    {
                        let mut n: usize = 0_usize;
                        'loop_: while (same) && ((n) < (3_usize)) {
                            'for_body: {
                                same =   (   std_chrono___time_reader_char__std_char_traits_char__::lower (   * ((std_basic_string_view_char__std_char_traits_char__ :: operator_index ( LvalueRef::bind(&raw const name ) , n , ) ).as_ptr() as *const libc::c_char )   , ) as i32   ) == (   read [   n   ] as i32   )   ;
                            }
                            n.prefix_inc();
                        }
                    }
                    if !(same) {
                        break 'for_body;
                    }
                    (*to) = i;
                    if (   ( std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(&raw const name ) , ) ) == ( 3_usize )   ) || ( std_chrono___time_reader_char__std_char_traits_char__::at_end ( LvalueRef::bind(this ) , ) ) || (   (   std_chrono___time_reader_char__std_char_traits_char__::lower ( std_chrono___time_reader_char__std_char_traits_char__::peek ( LvalueRef::bind(this ) , ) , ) as i32   ) != (   ( * ((std_basic_string_view_char__std_char_traits_char__ :: operator_index ( LvalueRef::bind(&raw const name ) , 3_usize , ) ).as_ptr() as *const libc::c_char ) ) as i32   )   ) { ;
return ;
;
}
                    {
                        let mut n: usize = 3_usize;
                        'loop_: while (n)
                            < (std_basic_string_view_char__std_char_traits_char__::size(
                                LvalueRef::bind(&raw const name),
                            ))
                        {
                            'for_body: {
                                std_chrono___time_reader_char__std_char_traits_char__::expect_letter ( LvalueRef::bind(this ) ,   * ((std_basic_string_view_char__std_char_traits_char__ :: operator_index ( LvalueRef::bind(&raw const name ) , n , ) ).as_ptr() as *const libc::c_char )   , ) ;
                            }
                            n.prefix_inc();
                        }
                    };
                    return;
                }
                i.prefix_inc();
            }
        }
        (*this).good_ = false;
    }
}
pub unsafe fn __make_307(
    d: LvalueRef<std_chrono_day>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_ptr() as *mut std_chrono_day;
    let p = p.as_ptr() as *const std_chrono___parsed;
    (*d) = {
        let mut __v: std_chrono_day = ZeroInitialization::zero_init();
        std_chrono_day::constructor_2(&raw mut __v, (*p).day as u32);
        __v
    };
    return ((*p).day) != (-100000 as i32);
}
pub unsafe fn __make_308(
    m: LvalueRef<std_chrono_month>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let m = m.as_ptr() as *mut std_chrono_month;
    let p = p.as_ptr() as *const std_chrono___parsed;
    (*m) = {
        let mut __v: std_chrono_month = ZeroInitialization::zero_init();
        std_chrono_month::constructor_2(&raw mut __v, (*p).month as u32);
        __v
    };
    return ((*p).month) != (-100000 as i32);
}
pub unsafe fn __make_309(
    y: LvalueRef<std_chrono_year>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let y = y.as_ptr() as *mut std_chrono_year;
    let p = p.as_ptr() as *const std_chrono___parsed;
    let mut good: bool = true;
    (*y) =
        std_chrono___parsed::get_year(LvalueRef::bind(&raw const (*p)), LvalueRef::bind(&mut good));
    return good;
}
pub unsafe fn __make_310(
    d: LvalueRef<std_chrono_weekday>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_ptr() as *mut std_chrono_weekday;
    let p = p.as_ptr() as *const std_chrono___parsed;
    (*d) = {
        let mut __v: std_chrono_weekday = ZeroInitialization::zero_init();
        std_chrono_weekday::constructor_2(&raw mut __v, (*p).weekday as u32);
        __v
    };
    return ((*p).weekday) != (-100000 as i32);
}
pub unsafe fn __make_311(
    d: LvalueRef<std_chrono_month_day>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_ptr() as *mut std_chrono_month_day;
    let p = p.as_ptr() as *const std_chrono___parsed;
    let mut m: std_chrono_month = <std_chrono_month>::default();
    let mut in_: std_chrono_day = <std_chrono_day>::default();
    let good: bool = (__make_308(LvalueRef::bind(&mut m), LvalueRef::bind(p)))
        && (__make_307(LvalueRef::bind(&mut in_), LvalueRef::bind(p)));
    (*d) = {
        let _a: *const std_chrono_month = &m;
        operator_div_220(LvalueRef::bind(_a), LvalueRef::bind(&in_))
    };
    return (good) && (std_chrono_month_day::ok(LvalueRef::bind(&raw const (*d))));
}
pub unsafe fn __make_312(
    d: LvalueRef<std_chrono_year_month>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_ptr() as *mut std_chrono_year_month;
    let p = p.as_ptr() as *const std_chrono___parsed;
    let mut m: std_chrono_month = <std_chrono_month>::default();
    let mut good: bool = __make_308(LvalueRef::bind(&mut m), LvalueRef::bind(p));
    {
        temporary!(__tmp_507: std_chrono_year = ZeroInitialization::zero_init());
        (*d) = {
            temporary!(
                __tmp_507 = std_chrono___parsed::get_year(
                    LvalueRef::bind(&raw const (*p)),
                    LvalueRef::bind(&mut good),
                )
            );
            operator_div_219(LvalueRef::bind(&mut __tmp_507), LvalueRef::bind(&m))
        }
    };
    return good;
}
pub unsafe fn __make_313(
    d: LvalueRef<std_chrono_year_month_day>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_ptr() as *mut std_chrono_year_month_day;
    let p = p.as_ptr() as *const std_chrono___parsed;
    let mut good: bool = true;
    {
        temporary!(__tmp_508: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
        (*d) = {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_3(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_508 = std_chrono___parsed::date(
                        LvalueRef::bind(&raw const (*p)),
                        LvalueRef::bind(&mut good),
                    )
                )),
            );
            __v
        }
    };
    return good;
}
pub unsafe fn __time_of_314(
    p: LvalueRef<Const<std_chrono___parsed>>,
    good: LvalueRef<bool>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let p = p.as_ptr() as *const std_chrono___parsed;
    let good = good.as_ptr() as *mut bool;
    return {
        temporary!(__tmp_511: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_510: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_509: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_513: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_512: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_509,
                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_3(
                    &raw mut __tmp_509,
                    LvalueRef::bind(temporary!(
                        __tmp_510,
                        std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                            &raw mut __tmp_510,
                            LvalueRef::bind(temporary!(
                                __tmp_511 = std_chrono___parsed::time(
                                    LvalueRef::bind(&raw const (*p)),
                                    LvalueRef::bind(good),
                                )
                            ))
                        )
                    ))
                )
            );
            temporary!(
                __tmp_512,
                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                    &raw mut __tmp_512,
                    LvalueRef::bind(temporary!(__tmp_513 = (*p).fraction as i64))
                )
            );
            operator_add_91(
                LvalueRef::bind(&mut __tmp_509),
                LvalueRef::bind(&mut __tmp_512),
            )
        }
    };
}
pub unsafe fn __time_of_315(
    p: LvalueRef<Const<std_chrono___parsed>>,
    good: LvalueRef<bool>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let p = p.as_ptr() as *const std_chrono___parsed;
    let good = good.as_ptr() as *mut bool;
    return {
        temporary!(__tmp_515: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_514: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_517: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_516: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_514,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __tmp_514,
                    LvalueRef::bind(temporary!(
                        __tmp_515 = std_chrono___parsed::time(
                            LvalueRef::bind(&raw const (*p)),
                            LvalueRef::bind(good),
                        )
                    ))
                )
            );
            temporary!(
                __tmp_516,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __tmp_516,
                    LvalueRef::bind(temporary!(__tmp_517 = (*p).fraction as i64))
                )
            );
            operator_add_89(
                LvalueRef::bind(&mut __tmp_514),
                LvalueRef::bind(&mut __tmp_516),
            )
        }
    };
}
pub unsafe fn __time_of_316(
    p: LvalueRef<Const<std_chrono___parsed>>,
    good: LvalueRef<bool>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let p = p.as_ptr() as *const std_chrono___parsed;
    let good = good.as_ptr() as *mut bool;
    return {
        temporary!(__tmp_519: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_518: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_521: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_520: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_518,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __tmp_518,
                    LvalueRef::bind(temporary!(
                        __tmp_519 = std_chrono___parsed::time(
                            LvalueRef::bind(&raw const (*p)),
                            LvalueRef::bind(good),
                        )
                    ))
                )
            );
            temporary!(
                __tmp_520,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __tmp_520,
                    LvalueRef::bind(temporary!(__tmp_521 = (*p).fraction as i64))
                )
            );
            operator_add_89(
                LvalueRef::bind(&mut __tmp_518),
                LvalueRef::bind(&mut __tmp_520),
            )
        }
    };
}
pub unsafe fn __time_of_317(
    p: LvalueRef<Const<std_chrono___parsed>>,
    good: LvalueRef<bool>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let p = p.as_ptr() as *const std_chrono___parsed;
    let good = good.as_ptr() as *mut bool;
    return {
        temporary!(__tmp_523: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_522: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_525: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_524: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_522,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __tmp_522,
                    LvalueRef::bind(temporary!(
                        __tmp_523 = std_chrono___parsed::time(
                            LvalueRef::bind(&raw const (*p)),
                            LvalueRef::bind(good),
                        )
                    ))
                )
            );
            temporary!(
                __tmp_524,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __tmp_524,
                    LvalueRef::bind(temporary!(__tmp_525 = (*p).fraction as i64))
                )
            );
            operator_add_89(
                LvalueRef::bind(&mut __tmp_522),
                LvalueRef::bind(&mut __tmp_524),
            )
        }
    };
}
pub unsafe fn __make_318(
    d: LvalueRef<std_chrono_duration_long__std_ratio_60__1__>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_ptr() as *mut std_chrono_duration_long__std_ratio_60__1__;
    let p = p.as_ptr() as *const std_chrono___parsed;
    let mut good: bool = (std_chrono___parsed::has_time(LvalueRef::bind(&raw const (*p))))
        || (((*p).days) != ((-100000 as i32) as i64));
    let mut time: std_chrono_duration_long__std_ratio_1__1__ =
        __time_of_317(LvalueRef::bind(p), LvalueRef::bind(&mut good));
    if ((*p).days) != ((-100000 as i32) as i64) {
        {
            temporary!(__tmp_527: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_526: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_526,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                        &raw mut __tmp_526,
                        LvalueRef::bind(temporary!(
                            __tmp_527,
                            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                                &raw mut __tmp_527,
                                LvalueRef::bind(&(*p).days)
                            )
                        ))
                    )
                );
                std_chrono_duration_long__std_ratio_1__1__::operator_add_assign(
                    LvalueRef::bind(&raw mut time),
                    LvalueRef::bind(&mut __tmp_526),
                )
            }
        };
    }
    (*d) = duration_cast_78(LvalueRef::bind(&time));
    return good;
}
pub unsafe fn __make_319(
    d: LvalueRef<std_chrono_duration_long__std_ratio_1__1__>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1__;
    let p = p.as_ptr() as *const std_chrono___parsed;
    let mut good: bool = (std_chrono___parsed::has_time(LvalueRef::bind(&raw const (*p))))
        || (((*p).days) != ((-100000 as i32) as i64));
    let mut time: std_chrono_duration_long__std_ratio_1__1__ =
        __time_of_315(LvalueRef::bind(p), LvalueRef::bind(&mut good));
    if ((*p).days) != ((-100000 as i32) as i64) {
        {
            temporary!(__tmp_529: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_528: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_528,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                        &raw mut __tmp_528,
                        LvalueRef::bind(temporary!(
                            __tmp_529,
                            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                                &raw mut __tmp_529,
                                LvalueRef::bind(&(*p).days)
                            )
                        ))
                    )
                );
                std_chrono_duration_long__std_ratio_1__1__::operator_add_assign(
                    LvalueRef::bind(&raw mut time),
                    LvalueRef::bind(&mut __tmp_528),
                )
            }
        };
    }
    (*d) = duration_cast_80(LvalueRef::bind(&time));
    return good;
}
pub unsafe fn __make_320(
    d: LvalueRef<std_chrono_duration_long__std_ratio_1__1000__>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1000__;
    let p = p.as_ptr() as *const std_chrono___parsed;
    let mut good: bool = (std_chrono___parsed::has_time(LvalueRef::bind(&raw const (*p))))
        || (((*p).days) != ((-100000 as i32) as i64));
    let mut time: std_chrono_duration_long__std_ratio_1__1000__ =
        __time_of_314(LvalueRef::bind(p), LvalueRef::bind(&mut good));
    if ((*p).days) != ((-100000 as i32) as i64) {
        {
            temporary!(__tmp_531: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_530: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_530,
                    std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                        &raw mut __tmp_530,
                        LvalueRef::bind(temporary!(
                            __tmp_531,
                            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                                &raw mut __tmp_531,
                                LvalueRef::bind(&(*p).days)
                            )
                        ))
                    )
                );
                std_chrono_duration_long__std_ratio_1__1000__::operator_add_assign(
                    LvalueRef::bind(&raw mut time),
                    LvalueRef::bind(&mut __tmp_530),
                )
            }
        };
    }
    (*d) = duration_cast_81(LvalueRef::bind(&time));
    return good;
}
pub unsafe fn __make_321(
    t: LvalueRef<
        std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___,
    >,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let t =  t.as_ptr() as *mut std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___  ;
    let p = p.as_ptr() as *const std_chrono___parsed;
    let mut good: bool = true;
    let date : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = std_chrono___parsed::date ( LvalueRef::bind(&raw const ( * p ) ) , LvalueRef ::bind ( & mut good ) , ) ;
    let time: std_chrono_duration_long__std_ratio_1__1000__ =
        __time_of_314(LvalueRef::bind(p), LvalueRef::bind(&mut good));
    if ((*p).second) == (60) {
        good = false;
    }
    {
        temporary!(__tmp_534: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_533: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
        temporary!(__tmp_532: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___ = ZeroInitialization::zero_init());
        (*t) = {
            temporary!(
                __tmp_532 = {
                    temporary!(__tmp_533, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __tmp_533, LvalueRef::bind(temporary!(__tmp_534 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const date ) , ) ) )) );
                    operator_add_117(LvalueRef::bind(&mut __tmp_533), LvalueRef::bind(&time))
                }
            );
            time_point_cast_113(LvalueRef::bind(&mut __tmp_532))
        }
    };
    return good;
}
pub unsafe fn __make_322(
    t: LvalueRef<
        std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
    >,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let t =  t.as_ptr() as *mut std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___  ;
    let p = p.as_ptr() as *const std_chrono___parsed;
    let mut good: bool = true;
    let date : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = std_chrono___parsed::date ( LvalueRef::bind(&raw const ( * p ) ) , LvalueRef ::bind ( & mut good ) , ) ;
    let time: std_chrono_duration_long__std_ratio_1__1__ =
        __time_of_315(LvalueRef::bind(p), LvalueRef::bind(&mut good));
    if ((*p).second) == (60) {
        good = false;
    }
    {
        temporary!(__tmp_537: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_536: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
        temporary!(__tmp_535: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ = ZeroInitialization::zero_init());
        (*t) = {
            temporary!(
                __tmp_535 = {
                    temporary!(__tmp_536, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __tmp_536, LvalueRef::bind(temporary!(__tmp_537 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const date ) , ) ) )) );
                    operator_add_118(LvalueRef::bind(&mut __tmp_536), LvalueRef::bind(&time))
                }
            );
            time_point_cast_114(LvalueRef::bind(&mut __tmp_535))
        }
    };
    return good;
}
pub unsafe fn __make_323(
    t: LvalueRef<
        std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___,
    >,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let t =  t.as_ptr() as *mut std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
    let p = p.as_ptr() as *const std_chrono___parsed;
    let mut good: bool = true;
    let date : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = std_chrono___parsed::date ( LvalueRef::bind(&raw const ( * p ) ) , LvalueRef ::bind ( & mut good ) , ) ;
    let time: std_chrono_duration_long__std_ratio_1__1__ =
        __time_of_316(LvalueRef::bind(p), LvalueRef::bind(&mut good));
    if ((*p).second) == (60) {
        good = false;
    }
    {
        temporary!(__tmp_540: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_539: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
        temporary!(__tmp_538: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ = ZeroInitialization::zero_init());
        (*t) = {
            temporary!(
                __tmp_538 = {
                    temporary!(__tmp_539, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __tmp_539, LvalueRef::bind(temporary!(__tmp_540 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const date ) , ) ) )) );
                    operator_add_118(LvalueRef::bind(&mut __tmp_539), LvalueRef::bind(&time))
                }
            );
            time_point_cast_115(LvalueRef::bind(&mut __tmp_538))
        }
    };
    return good;
}
pub unsafe fn __make_324(
    t: LvalueRef<
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    >,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let t =  t.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let p = p.as_ptr() as *const std_chrono___parsed;
    object!(local, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::constructor_1());
    if !(__make_322(LvalueRef::bind(&mut local), LvalueRef::bind(p))) {
        return false;
    }
    {
        temporary!(__tmp_541: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        (*t) = {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_541 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const local ) , ) ) )) ;
            __v
        }
    };
    if ((*p).offset) != (-100000 as i32) {
        {
            temporary!(__tmp_543: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_542: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_542 = {
                        temporary!(
                            __tmp_543,
                            std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                                &raw mut __tmp_543,
                                LvalueRef::bind(&(*p).offset)
                            )
                        );
                        duration_cast_71(LvalueRef::bind(&mut __tmp_543))
                    }
                );
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ :: operator_sub_assign ( LvalueRef::bind(&raw mut ( * t ) ) , LvalueRef ::bind ( & mut __tmp_542 ) , )
            }
        };
    }
    return true;
}
pub unsafe fn __make_325(
    t: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let t =  t.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___  ;
    let p = p.as_ptr() as *const std_chrono___parsed;
    object!(local, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___::constructor_1());
    if !(__make_321(LvalueRef::bind(&mut local), LvalueRef::bind(p))) {
        return false;
    }
    {
        temporary!(__tmp_544: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        (*t) = {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_544 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___::time_since_epoch ( LvalueRef::bind(&raw const local ) , ) ) )) ;
            __v
        }
    };
    if ((*p).offset) != (-100000 as i32) {
        {
            temporary!(__tmp_546: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_545: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_545 = {
                        temporary!(
                            __tmp_546,
                            std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                                &raw mut __tmp_546,
                                LvalueRef::bind(&(*p).offset)
                            )
                        );
                        duration_cast_70(LvalueRef::bind(&mut __tmp_546))
                    }
                );
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ :: operator_sub_assign ( LvalueRef::bind(&raw mut ( * t ) ) , LvalueRef ::bind ( & mut __tmp_545 ) , )
            }
        };
    }
    return true;
}
pub unsafe fn __make_326(
    t: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let t =  t.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    let p = p.as_ptr() as *const std_chrono___parsed;
    object!(local, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_1());
    if !(__make_323(LvalueRef::bind(&mut local), LvalueRef::bind(p))) {
        return false;
    }
    {
        temporary!(__tmp_547: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        (*t) = {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_547 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const local ) , ) ) )) ;
            __v
        }
    };
    if ((*p).offset) != (-100000 as i32) {
        {
            temporary!(__tmp_549: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_548: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_548 = {
                        temporary!(
                            __tmp_549,
                            std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                                &raw mut __tmp_549,
                                LvalueRef::bind(&(*p).offset)
                            )
                        );
                        duration_cast_86(LvalueRef::bind(&mut __tmp_549))
                    }
                );
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ :: operator_sub_assign ( LvalueRef::bind(&raw mut ( * t ) ) , LvalueRef ::bind ( & mut __tmp_548 ) , )
            }
        };
    }
    return true;
}
pub static mut value_327: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 3 as u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___fraction_width_std_chrono_duration_long__std_ratio_1__1000___ {
    __empty: EmptyObject,
}
pub static mut value_328: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0 as u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___fraction_width_std_chrono_duration_long__std_ratio_1__1___ {
    __empty: EmptyObject,
}
pub static mut value_329: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0 as u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___fraction_width_std_chrono_duration_long__std_ratio_86400__1___ {
    __empty: EmptyObject,
}
pub static mut value_330: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___fraction_width_std_chrono_year_month_day_ {
    __empty: EmptyObject,
}
pub static mut value_331: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___fraction_width_std_chrono_year_month_ {
    __empty: EmptyObject,
}
pub static mut value_332: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___fraction_width_std_chrono_month_day_ {
    __empty: EmptyObject,
}
pub static mut value_333: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___fraction_width_std_chrono_month_ {
    __empty: EmptyObject,
}
pub static mut value_334: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___fraction_width_std_chrono_weekday_ {
    __empty: EmptyObject,
}
pub static mut value_335: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___fraction_width_std_chrono_year_ {
    __empty: EmptyObject,
}
pub static mut value_336: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___fraction_width_std_chrono_day_ {
    __empty: EmptyObject,
}
pub static mut value_337: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0 as u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___fraction_width_std_chrono_duration_long__std_ratio_60__1___ {
    __empty: EmptyObject,
}
pub unsafe fn from_stream_338(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_duration_long__std_ratio_60__1__>,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut std_chrono_duration_long__std_ratio_60__1__;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                0 as u32
            )
        );
        let mut result: std_chrono_duration_long__std_ratio_60__1__ =
            <std_chrono_duration_long__std_ratio_60__1__>::default();
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_318(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_339(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value =  value.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___  ;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                3 as u32
            )
        );
        object!(result, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___::constructor_1());
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_325(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_340(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<
        std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
    >,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value =  value.as_ptr() as *mut std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___  ;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                0 as u32
            )
        );
        object!(result, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::constructor_1());
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_322(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_341(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value =  value.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                0 as u32
            )
        );
        object!(result, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_1());
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_326(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_342(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_year_month_day>,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut std_chrono_year_month_day;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                0 as u32
            )
        );
        let mut result: std_chrono_year_month_day = <std_chrono_year_month_day>::default();
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_313(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_343(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_year_month>,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut std_chrono_year_month;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                0 as u32
            )
        );
        let mut result: std_chrono_year_month = <std_chrono_year_month>::default();
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_312(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_344(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_month_day>,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut std_chrono_month_day;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                0 as u32
            )
        );
        let mut result: std_chrono_month_day = <std_chrono_month_day>::default();
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_311(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_345(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_month>,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut std_chrono_month;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                0 as u32
            )
        );
        let mut result: std_chrono_month = <std_chrono_month>::default();
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_308(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_346(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_weekday>,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut std_chrono_weekday;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                0 as u32
            )
        );
        let mut result: std_chrono_weekday = <std_chrono_weekday>::default();
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_310(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_347(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_year>,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut std_chrono_year;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                0 as u32
            )
        );
        let mut result: std_chrono_year = <std_chrono_year>::default();
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_309(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_348(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_day>,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut std_chrono_day;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                0 as u32
            )
        );
        let mut result: std_chrono_day = <std_chrono_day>::default();
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_307(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_349(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_duration_long__std_ratio_1__1__>,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1__;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                0 as u32
            )
        );
        let mut result: std_chrono_duration_long__std_ratio_1__1__ =
            <std_chrono_duration_long__std_ratio_1__1__>::default();
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_319(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_350(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_duration_long__std_ratio_1__1000__>,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1000__;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                3 as u32
            )
        );
        let mut result: std_chrono_duration_long__std_ratio_1__1000__ =
            <std_chrono_duration_long__std_ratio_1__1000__>::default();
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_320(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn from_stream_351(
    in_: LvalueRef<Stream>,
    mut format: *const libc::c_char,
    value: LvalueRef<
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    >,
    mut name: *mut Vec<libc::c_char>,
    mut offset: *mut std_chrono_duration_long__std_ratio_60__1__,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let value =  value.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    if !((*in_).is_good()) {
        (*in_).set_state(Stream::FAIL);
    } else {
        let mut parsed: std_chrono___parsed = <std_chrono___parsed>::default();
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind(in_),
                LvalueRef::bind(&mut parsed),
                LvalueRef::bind(&mut zone),
                0 as u32
            )
        );
        object!(result, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_1());
        if (std_chrono___time_reader_char__std_char_traits_char__::read(
            LvalueRef::bind(&raw mut reader),
            format,
        )) && (__make_324(LvalueRef::bind(&mut result), LvalueRef::bind(&parsed)))
        {
            (*value) = result;
            if !(name).is_null() {
                {
                    (*name) = (zone).clone();
                };
            }
            if (!(offset).is_null()) && ((parsed.offset) != (-100000 as i32)) {
                (*offset) = {
                    let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                        ZeroInitialization::zero_init();
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        &raw mut __v,
                        LvalueRef::bind(&parsed.offset),
                    );
                    __v
                };
            }
        } else {
            (*in_).set_state(Stream::FAIL);
        }
    }
    return LvalueRef::bind(in_);
}
pub unsafe fn operator_shr_352(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser =  parser.as_ptr() as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____  ;
    return LvalueRef ::bind (  (  { let _format: *const libc::c_char  = ( * parser ) . format ; let _value: *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = & mut ( * ( * parser ) . value ) ; let _name: *mut Vec<libc::c_char>  = ( * parser ) . name ; let _offset: *mut std_chrono_duration_long__std_ratio_60__1__  = ( * parser ) . offset ; from_stream_351 ( LvalueRef ::bind ( in_ ) , _format , LvalueRef ::bind ( _value ) , _name , _offset , ) }   ).as_ptr() as *mut Stream   ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____ { pub format : *const libc::c_char , pub value : *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ , pub name : *mut Vec<libc::c_char> , pub offset : *mut std_chrono_duration_long__std_ratio_60__1__ , }
pub unsafe fn operator_shr_353(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser =  parser.as_ptr() as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___  ;
    return LvalueRef::bind(
        ({
            let _format: *const libc::c_char = (*parser).format;
            let _value: *mut std_chrono_duration_long__std_ratio_60__1__ = &mut (*(*parser).value);
            let _name: *mut Vec<libc::c_char> = (*parser).name;
            let _offset: *mut std_chrono_duration_long__std_ratio_60__1__ = (*parser).offset;
            from_stream_338(
                LvalueRef::bind(in_),
                _format,
                LvalueRef::bind(_value),
                _name,
                _offset,
            )
        })
        .as_ptr() as *mut Stream,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___
{
    pub format: *const libc::c_char,
    pub value: *mut std_chrono_duration_long__std_ratio_60__1__,
    pub name: *mut Vec<libc::c_char>,
    pub offset: *mut std_chrono_duration_long__std_ratio_60__1__,
}
pub unsafe fn operator_shr_354(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000____ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser =  parser.as_ptr() as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000____  ;
    return LvalueRef ::bind (  (  { let _format: *const libc::c_char  = ( * parser ) . format ; let _value: *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___  = & mut ( * ( * parser ) . value ) ; let _name: *mut Vec<libc::c_char>  = ( * parser ) . name ; let _offset: *mut std_chrono_duration_long__std_ratio_60__1__  = ( * parser ) . offset ; from_stream_339 ( LvalueRef ::bind ( in_ ) , _format , LvalueRef ::bind ( _value ) , _name , _offset , ) }   ).as_ptr() as *mut Stream   ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000____ { pub format : *const libc::c_char , pub value : *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ , pub name : *mut Vec<libc::c_char> , pub offset : *mut std_chrono_duration_long__std_ratio_60__1__ , }
pub unsafe fn operator_shr_355(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1____ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser =  parser.as_ptr() as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1____  ;
    return LvalueRef ::bind (  (  { let _format: *const libc::c_char  = ( * parser ) . format ; let _value: *mut std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___  = & mut ( * ( * parser ) . value ) ; let _name: *mut Vec<libc::c_char>  = ( * parser ) . name ; let _offset: *mut std_chrono_duration_long__std_ratio_60__1__  = ( * parser ) . offset ; from_stream_340 ( LvalueRef ::bind ( in_ ) , _format , LvalueRef ::bind ( _value ) , _name , _offset , ) }   ).as_ptr() as *mut Stream   ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1____
{
    pub format: *const libc::c_char,
    pub value:
        *mut std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
    pub name: *mut Vec<libc::c_char>,
    pub offset: *mut std_chrono_duration_long__std_ratio_60__1__,
}
pub unsafe fn operator_shr_356(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser =  parser.as_ptr() as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____  ;
    return LvalueRef ::bind (  (  { let _format: *const libc::c_char  = ( * parser ) . format ; let _value: *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & mut ( * ( * parser ) . value ) ; let _name: *mut Vec<libc::c_char>  = ( * parser ) . name ; let _offset: *mut std_chrono_duration_long__std_ratio_60__1__  = ( * parser ) . offset ; from_stream_341 ( LvalueRef ::bind ( in_ ) , _format , LvalueRef ::bind ( _value ) , _name , _offset , ) }   ).as_ptr() as *mut Stream   ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____ { pub format : *const libc::c_char , pub value : *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ , pub name : *mut Vec<libc::c_char> , pub offset : *mut std_chrono_duration_long__std_ratio_60__1__ , }
pub unsafe fn operator_shr_357(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<
        Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_day_>,
    >,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser = parser.as_ptr()
        as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_day_;
    return LvalueRef::bind(
        ({
            let _format: *const libc::c_char = (*parser).format;
            let _value: *mut std_chrono_year_month_day = &mut (*(*parser).value);
            let _name: *mut Vec<libc::c_char> = (*parser).name;
            let _offset: *mut std_chrono_duration_long__std_ratio_60__1__ = (*parser).offset;
            from_stream_342(
                LvalueRef::bind(in_),
                _format,
                LvalueRef::bind(_value),
                _name,
                _offset,
            )
        })
        .as_ptr() as *mut Stream,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_day_ {
    pub format: *const libc::c_char,
    pub value: *mut std_chrono_year_month_day,
    pub name: *mut Vec<libc::c_char>,
    pub offset: *mut std_chrono_duration_long__std_ratio_60__1__,
}
pub unsafe fn operator_shr_358(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<
        Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_>,
    >,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser = parser.as_ptr()
        as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_;
    return LvalueRef::bind(
        ({
            let _format: *const libc::c_char = (*parser).format;
            let _value: *mut std_chrono_year_month = &mut (*(*parser).value);
            let _name: *mut Vec<libc::c_char> = (*parser).name;
            let _offset: *mut std_chrono_duration_long__std_ratio_60__1__ = (*parser).offset;
            from_stream_343(
                LvalueRef::bind(in_),
                _format,
                LvalueRef::bind(_value),
                _name,
                _offset,
            )
        })
        .as_ptr() as *mut Stream,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_ {
    pub format: *const libc::c_char,
    pub value: *mut std_chrono_year_month,
    pub name: *mut Vec<libc::c_char>,
    pub offset: *mut std_chrono_duration_long__std_ratio_60__1__,
}
pub unsafe fn operator_shr_359(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<
        Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_day_>,
    >,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser = parser.as_ptr()
        as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_day_;
    return LvalueRef::bind(
        ({
            let _format: *const libc::c_char = (*parser).format;
            let _value: *mut std_chrono_month_day = &mut (*(*parser).value);
            let _name: *mut Vec<libc::c_char> = (*parser).name;
            let _offset: *mut std_chrono_duration_long__std_ratio_60__1__ = (*parser).offset;
            from_stream_344(
                LvalueRef::bind(in_),
                _format,
                LvalueRef::bind(_value),
                _name,
                _offset,
            )
        })
        .as_ptr() as *mut Stream,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_day_ {
    pub format: *const libc::c_char,
    pub value: *mut std_chrono_month_day,
    pub name: *mut Vec<libc::c_char>,
    pub offset: *mut std_chrono_duration_long__std_ratio_60__1__,
}
pub unsafe fn operator_shr_360(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<
        Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_>,
    >,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser = parser.as_ptr()
        as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_;
    return LvalueRef::bind(
        ({
            let _format: *const libc::c_char = (*parser).format;
            let _value: *mut std_chrono_month = &mut (*(*parser).value);
            let _name: *mut Vec<libc::c_char> = (*parser).name;
            let _offset: *mut std_chrono_duration_long__std_ratio_60__1__ = (*parser).offset;
            from_stream_345(
                LvalueRef::bind(in_),
                _format,
                LvalueRef::bind(_value),
                _name,
                _offset,
            )
        })
        .as_ptr() as *mut Stream,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_ {
    pub format: *const libc::c_char,
    pub value: *mut std_chrono_month,
    pub name: *mut Vec<libc::c_char>,
    pub offset: *mut std_chrono_duration_long__std_ratio_60__1__,
}
pub unsafe fn operator_shr_361(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<
        Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_weekday_>,
    >,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser = parser.as_ptr()
        as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_weekday_;
    return LvalueRef::bind(
        ({
            let _format: *const libc::c_char = (*parser).format;
            let _value: *mut std_chrono_weekday = &mut (*(*parser).value);
            let _name: *mut Vec<libc::c_char> = (*parser).name;
            let _offset: *mut std_chrono_duration_long__std_ratio_60__1__ = (*parser).offset;
            from_stream_346(
                LvalueRef::bind(in_),
                _format,
                LvalueRef::bind(_value),
                _name,
                _offset,
            )
        })
        .as_ptr() as *mut Stream,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_weekday_ {
    pub format: *const libc::c_char,
    pub value: *mut std_chrono_weekday,
    pub name: *mut Vec<libc::c_char>,
    pub offset: *mut std_chrono_duration_long__std_ratio_60__1__,
}
pub unsafe fn operator_shr_362(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<
        Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_>,
    >,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser = parser.as_ptr()
        as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_;
    return LvalueRef::bind(
        ({
            let _format: *const libc::c_char = (*parser).format;
            let _value: *mut std_chrono_year = &mut (*(*parser).value);
            let _name: *mut Vec<libc::c_char> = (*parser).name;
            let _offset: *mut std_chrono_duration_long__std_ratio_60__1__ = (*parser).offset;
            from_stream_347(
                LvalueRef::bind(in_),
                _format,
                LvalueRef::bind(_value),
                _name,
                _offset,
            )
        })
        .as_ptr() as *mut Stream,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_ {
    pub format: *const libc::c_char,
    pub value: *mut std_chrono_year,
    pub name: *mut Vec<libc::c_char>,
    pub offset: *mut std_chrono_duration_long__std_ratio_60__1__,
}
pub unsafe fn operator_shr_363(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_day_>>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser = parser.as_ptr()
        as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_day_;
    return LvalueRef::bind(
        ({
            let _format: *const libc::c_char = (*parser).format;
            let _value: *mut std_chrono_day = &mut (*(*parser).value);
            let _name: *mut Vec<libc::c_char> = (*parser).name;
            let _offset: *mut std_chrono_duration_long__std_ratio_60__1__ = (*parser).offset;
            from_stream_348(
                LvalueRef::bind(in_),
                _format,
                LvalueRef::bind(_value),
                _name,
                _offset,
            )
        })
        .as_ptr() as *mut Stream,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_day_ {
    pub format: *const libc::c_char,
    pub value: *mut std_chrono_day,
    pub name: *mut Vec<libc::c_char>,
    pub offset: *mut std_chrono_duration_long__std_ratio_60__1__,
}
pub unsafe fn operator_shr_364(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1___ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser =  parser.as_ptr() as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1___  ;
    return LvalueRef::bind(
        ({
            let _format: *const libc::c_char = (*parser).format;
            let _value: *mut std_chrono_duration_long__std_ratio_1__1__ = &mut (*(*parser).value);
            let _name: *mut Vec<libc::c_char> = (*parser).name;
            let _offset: *mut std_chrono_duration_long__std_ratio_60__1__ = (*parser).offset;
            from_stream_349(
                LvalueRef::bind(in_),
                _format,
                LvalueRef::bind(_value),
                _name,
                _offset,
            )
        })
        .as_ptr() as *mut Stream,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1___
{
    pub format: *const libc::c_char,
    pub value: *mut std_chrono_duration_long__std_ratio_1__1__,
    pub name: *mut Vec<libc::c_char>,
    pub offset: *mut std_chrono_duration_long__std_ratio_60__1__,
}
pub unsafe fn operator_shr_365(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1000___ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_ptr() as *mut Stream;
    let parser =  parser.as_ptr() as *const std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1000___  ;
    return LvalueRef::bind(
        ({
            let _format: *const libc::c_char = (*parser).format;
            let _value: *mut std_chrono_duration_long__std_ratio_1__1000__ =
                &mut (*(*parser).value);
            let _name: *mut Vec<libc::c_char> = (*parser).name;
            let _offset: *mut std_chrono_duration_long__std_ratio_60__1__ = (*parser).offset;
            from_stream_350(
                LvalueRef::bind(in_),
                _format,
                LvalueRef::bind(_value),
                _name,
                _offset,
            )
        })
        .as_ptr() as *mut Stream,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1000___
{
    pub format: *const libc::c_char,
    pub value: *mut std_chrono_duration_long__std_ratio_1__1000__,
    pub name: *mut Vec<libc::c_char>,
    pub offset: *mut std_chrono_duration_long__std_ratio_60__1__,
}pub unsafe fn parse_366 ( mut format : *const libc::c_char , value: LvalueRef<std_chrono_duration_long__std_ratio_60__1__ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___{
    let value = value.as_ptr() as *mut std_chrono_duration_long__std_ratio_60__1__;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___ { format : format , value : ( value ) , name : std::ptr::null_mut() , offset : std::ptr::null_mut() , } ;
}pub unsafe fn parse_367 ( mut format : *const libc::c_char , value: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____{
    let value =  value.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____ { format : format , value : ( value ) , name : std::ptr::null_mut() , offset : std::ptr::null_mut() , } ;
}pub unsafe fn parse_368 ( mut format : *const libc::c_char , value: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000____{
    let value =  value.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___  ;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000____ { format : format , value : ( value ) , name : std::ptr::null_mut() , offset : std::ptr::null_mut() , } ;
}pub unsafe fn parse_369 ( mut format : *const libc::c_char , value: LvalueRef<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1____{
    let value =  value.as_ptr() as *mut std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___  ;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1____ { format : format , value : ( value ) , name : std::ptr::null_mut() , offset : std::ptr::null_mut() , } ;
}pub unsafe fn parse_370 ( mut format : *const libc::c_char , value: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____{
    let value =  value.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____ { format : format , value : ( value ) , name : std::ptr::null_mut() , offset : std::ptr::null_mut() , } ;
}
pub unsafe fn parse_371(
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_year_month_day>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_day_ {
    let value = value.as_ptr() as *mut std_chrono_year_month_day;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_day_ {
        format: format,
        value: (value),
        name: std::ptr::null_mut(),
        offset: std::ptr::null_mut(),
    };
}
pub unsafe fn parse_372(
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_year_month>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_ {
    let value = value.as_ptr() as *mut std_chrono_year_month;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_ {
        format: format,
        value: (value),
        name: std::ptr::null_mut(),
        offset: std::ptr::null_mut(),
    };
}
pub unsafe fn parse_373(
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_month_day>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_day_ {
    let value = value.as_ptr() as *mut std_chrono_month_day;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_day_ {
        format: format,
        value: (value),
        name: std::ptr::null_mut(),
        offset: std::ptr::null_mut(),
    };
}
pub unsafe fn parse_374(
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_month>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_ {
    let value = value.as_ptr() as *mut std_chrono_month;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_ {
        format: format,
        value: (value),
        name: std::ptr::null_mut(),
        offset: std::ptr::null_mut(),
    };
}
pub unsafe fn parse_375(
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_weekday>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_weekday_ {
    let value = value.as_ptr() as *mut std_chrono_weekday;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_weekday_ {
        format: format,
        value: (value),
        name: std::ptr::null_mut(),
        offset: std::ptr::null_mut(),
    };
}
pub unsafe fn parse_376(
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_year>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_ {
    let value = value.as_ptr() as *mut std_chrono_year;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_ {
        format: format,
        value: (value),
        name: std::ptr::null_mut(),
        offset: std::ptr::null_mut(),
    };
}
pub unsafe fn parse_377(
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_day>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_day_ {
    let value = value.as_ptr() as *mut std_chrono_day;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_day_ {
        format: format,
        value: (value),
        name: std::ptr::null_mut(),
        offset: std::ptr::null_mut(),
    };
}
pub unsafe fn parse_378(
    mut format: *const libc::c_char,
    value: LvalueRef<std_chrono_duration_long__std_ratio_1__1__>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1___
{
    let value = value.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1__;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1___ { format : format , value : ( value ) , name : std::ptr::null_mut() , offset : std::ptr::null_mut() , } ;
}pub unsafe fn parse_379 ( mut format : *const libc::c_char , value: LvalueRef<std_chrono_duration_long__std_ratio_1__1000__ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1000___{
    let value = value.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1000__;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1000___ { format : format , value : ( value ) , name : std::ptr::null_mut() , offset : std::ptr::null_mut() , } ;
}pub unsafe fn parse_380 ( format: LvalueRef<Const<Vec<libc::c_char> >>, value: LvalueRef<std_chrono_duration_long__std_ratio_60__1__ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___{
    let format = format.as_ptr() as *const Vec<libc::c_char>;
    let value = value.as_ptr() as *mut std_chrono_duration_long__std_ratio_60__1__;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___ { format : (  * format   ).as_ptr() , value : ( value ) , name : std::ptr::null_mut() , offset : std::ptr::null_mut() , } ;
}pub unsafe fn parse_381 ( mut format : *const libc::c_char , value: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >, name: LvalueRef<Vec<libc::c_char> >, offset: LvalueRef<std_chrono_duration_long__std_ratio_60__1__ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____{
    let value =  value.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let name = name.as_ptr() as *mut Vec<libc::c_char>;
    let offset = offset.as_ptr() as *mut std_chrono_duration_long__std_ratio_60__1__;
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____ { format : format , value : ( value ) , name : ( name ) , offset : ( offset ) , } ;
}
pub unsafe fn read_382(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_550: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_550 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    object!(value, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_1());
    {
        temporary!(__tmp_551: std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_551 = parse_367(format, LvalueRef::bind(&mut value),));
            operator_shr_352(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_551))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_291(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_552,) => {
                (*__tmp_552).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_383(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_553: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_553 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    object!(value, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___::constructor_1());
    {
        temporary!(__tmp_554: std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000____ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_554 = parse_368(format, LvalueRef::bind(&mut value),));
            operator_shr_354(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_554))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_293(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_555,) => {
                (*__tmp_555).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_384(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_556: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_556 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    object!(value, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::constructor_1());
    {
        temporary!(__tmp_557: std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1____ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_557 = parse_369(format, LvalueRef::bind(&mut value),));
            operator_shr_355(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_557))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_294(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_558,) => {
                (*__tmp_558).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_385(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_559: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_559 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    object!(value, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_1());
    {
        temporary!(__tmp_560: std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_560 = parse_370(format, LvalueRef::bind(&mut value),));
            operator_shr_356(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_560))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_295(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_561,) => {
                (*__tmp_561).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_386(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_562: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_562 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut value: std_chrono_year_month_day = <std_chrono_year_month_day>::default();
    {
        temporary!(__tmp_563: std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_day_ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_563 = parse_371(format, LvalueRef::bind(&mut value),));
            operator_shr_357(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_563))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_296(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_564,) => {
                (*__tmp_564).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_387(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_565: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_565 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut value: std_chrono_year_month = <std_chrono_year_month>::default();
    {
        temporary!(__tmp_566: std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_566 = parse_372(format, LvalueRef::bind(&mut value),));
            operator_shr_358(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_566))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_297(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_567,) => {
                (*__tmp_567).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_388(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_568: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_568 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut value: std_chrono_month_day = <std_chrono_month_day>::default();
    {
        temporary!(__tmp_569: std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_day_ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_569 = parse_373(format, LvalueRef::bind(&mut value),));
            operator_shr_359(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_569))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_298(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_570,) => {
                (*__tmp_570).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_389(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_571: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_571 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut value: std_chrono_month = <std_chrono_month>::default();
    {
        temporary!(__tmp_572: std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_572 = parse_374(format, LvalueRef::bind(&mut value),));
            operator_shr_360(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_572))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_299(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_573,) => {
                (*__tmp_573).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_390(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_574: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_574 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut value: std_chrono_weekday = <std_chrono_weekday>::default();
    {
        temporary!(__tmp_575: std_chrono___time_parser_char__std_char_traits_char___std_chrono_weekday_ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_575 = parse_375(format, LvalueRef::bind(&mut value),));
            operator_shr_361(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_575))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_300(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_576,) => {
                (*__tmp_576).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_391(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_577: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_577 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut value: std_chrono_year = <std_chrono_year>::default();
    {
        temporary!(__tmp_578: std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_578 = parse_376(format, LvalueRef::bind(&mut value),));
            operator_shr_362(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_578))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_301(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_579,) => {
                (*__tmp_579).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_392(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_580: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_580 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut value: std_chrono_day = <std_chrono_day>::default();
    {
        temporary!(__tmp_581: std_chrono___time_parser_char__std_char_traits_char___std_chrono_day_ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_581 = parse_377(format, LvalueRef::bind(&mut value),));
            operator_shr_363(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_581))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_302(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_582,) => {
                (*__tmp_582).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_393(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_583: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_583 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut value: std_chrono_duration_long__std_ratio_1__1__ =
        <std_chrono_duration_long__std_ratio_1__1__>::default();
    {
        temporary!(__tmp_584: std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1___ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_584 = parse_378(format, LvalueRef::bind(&mut value),));
            operator_shr_364(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_584))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_289(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_585,) => {
                (*__tmp_585).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_394(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_586: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_586 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut value: std_chrono_duration_long__std_ratio_60__1__ =
        <std_chrono_duration_long__std_ratio_60__1__>::default();
    {
        temporary!(__tmp_587: std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_587 = parse_366(format, LvalueRef::bind(&mut value),));
            operator_shr_353(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_587))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_288(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_588,) => {
                (*__tmp_588).put('\n' as libc::c_char);
            }
        };
    }
}
pub unsafe fn read_395(mut format: *const libc::c_char, mut text: *const libc::c_char) {
    let mut in_: Stream = {
        temporary!(__tmp_589: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_589 = std::slice::from_raw_parts(
                        text,
                        (0..).take_while(|&i| *(text).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut value: std_chrono_duration_long__std_ratio_1__1000__ =
        <std_chrono_duration_long__std_ratio_1__1000__>::default();
    {
        temporary!(__tmp_590: std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1000___ = ZeroInitialization::zero_init());
        {
            let _in_: *mut Stream = &mut in_;
            temporary!(__tmp_590 = parse_379(format, LvalueRef::bind(&mut value),));
            operator_shr_365(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_590))
        }
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((format) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c" of \'".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((text) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\': ".as_ptr()) as *const libc::c_char);
        }
    };
    if (in_).is_failed() {
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"fail\n".as_ptr()) as *const libc::c_char);
        };
    } else {
        match ((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_290(LvalueRef::bind(_out), LvalueRef::bind(&value))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_591,) => {
                (*__tmp_591).put('\n' as libc::c_char);
            }
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    read_382(c"%F %T".as_ptr(), c"2024-02-29 13:14:15".as_ptr());
    read_382(c"%F %T %z".as_ptr(), c"2024-02-29 13:14:15 +0530".as_ptr());
    read_382(c"%F".as_ptr(), c"2024-01-01".as_ptr());
    read_383(
        c"%Y/%m/%d %H:%M:%S".as_ptr(),
        c"2024/02/29 13:14:15.678".as_ptr(),
    );
    read_384(c"%F %R".as_ptr(), c"2024-02-29 13:14".as_ptr());
    read_385(c"%d %b %Y".as_ptr(), c"7 Mar 1999".as_ptr());
    read_385(
        c"%A, %B %d, %Y".as_ptr(),
        c"Monday, march 08, 1999".as_ptr(),
    );
    read_385(c"%F".as_ptr(), c"2023-02-29".as_ptr());
    read_386(c"%D".as_ptr(), c"12/31/99".as_ptr());
    read_386(c"%Y-%j".as_ptr(), c"2024-060".as_ptr());
    read_386(c"%G-W%V-%u".as_ptr(), c"2020-W53-7".as_ptr());
    read_386(c"%F".as_ptr(), c"2024-13-01".as_ptr());
    read_386(c"%F".as_ptr(), c"2024-1-1".as_ptr());
    read_387(c"%Y %b".as_ptr(), c"2024 feb".as_ptr());
    read_388(c"%m-%d".as_ptr(), c"02-29".as_ptr());
    read_389(c"%B".as_ptr(), c"september".as_ptr());
    read_390(c"%a".as_ptr(), c"wed".as_ptr());
    read_391(c"%y".as_ptr(), c"70".as_ptr());
    read_392(c"%d".as_ptr(), c"31".as_ptr());
    read_393(c"%H:%M:%S".as_ptr(), c"01:02:03".as_ptr());
    read_394(c"%H:%M".as_ptr(), c"100:02".as_ptr());
    read_395(c"%S".as_ptr(), c"5.25".as_ptr());
    read_393(c"%I:%M:%S %p".as_ptr(), c"12:00:01 AM".as_ptr());
    read_393(c"%I:%M %p".as_ptr(), c"11:59 pm".as_ptr());
    {
        let mut in_: Stream = {
            temporary!(__tmp_592: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Stream::from_bytes(
                string_bytes(&std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_592 = std::slice::from_raw_parts(
                            c"2024-01-02T03:04:05 +02:30 EET rest".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"2024-01-02T03:04:05 +02:30 EET rest".as_ptr())
                                    .add(i)
                                    != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    ))),
                    vec![0],
                )),
                (Stream::IN) | Stream::IN,
            )
        };
        let _dtor_in_ = DestroyGuard::new(&raw mut in_);
        object!(time, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_1());
        let mut zone: Vec<libc::c_char> = vec![0];
        let _dtor_zone = DestroyGuard::new(&raw mut zone);
        let mut rest: Vec<libc::c_char> = vec![0];
        let _dtor_rest = DestroyGuard::new(&raw mut rest);
        let mut offset: std_chrono_duration_long__std_ratio_60__1__ =
            <std_chrono_duration_long__std_ratio_60__1__>::default();
        {
            temporary!(__tmp_594: std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____ = ZeroInitialization::zero_init());
            match ((({
                let _in_: *mut Stream = &mut in_;
                temporary!(
                    __tmp_594 = parse_381(
                        c"%FT%T %Ez %Z".as_ptr(),
                        LvalueRef::bind(&mut time),
                        LvalueRef::bind(&mut zone),
                        LvalueRef::bind(&mut offset),
                    )
                );
                operator_shr_352(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_594))
            })
            .as_ptr() as *mut Stream) as *mut Stream,)
            {
                (__tmp_593,) => {
                    (*__tmp_593).extract_string(&mut rest);
                }
            }
        };
        match (match (match ((({
            let _out: *mut Stream = &mut (*match (match (match ((({
                let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                operator_shl_291(LvalueRef::bind(_out), LvalueRef::bind(&time))
            })
            .as_ptr()
                as *mut Stream)
                as *mut Stream,)
            {
                (__tmp_600,) => {
                    (*__tmp_600).put(' ' as libc::c_char);
                    &raw mut (*__tmp_600)
                }
            } as *mut Stream,)
            {
                (__tmp_599,) => {
                    (*__tmp_599).put_str(&string_bytes(&zone));
                    &raw mut (*__tmp_599)
                }
            } as *mut Stream,)
            {
                (__tmp_598,) => {
                    (*__tmp_598).put(' ' as libc::c_char);
                    &mut (*__tmp_598)
                }
            });
            operator_shl_288(LvalueRef::bind(_out), LvalueRef::bind(&offset))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_597,) => {
                (*__tmp_597).put(' ' as libc::c_char);
                &raw mut (*__tmp_597)
            }
        } as *mut Stream,)
        {
            (__tmp_596,) => {
                (*__tmp_596).put_str(&string_bytes(&rest));
                &raw mut (*__tmp_596)
            }
        } as *mut Stream,)
        {
            (__tmp_595,) => {
                (*__tmp_595).put('\n' as libc::c_char);
            }
        };
    }
    {
        let mut in_: Stream = {
            temporary!(__tmp_601: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Stream::from_bytes(
                string_bytes(&std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_601 = std::slice::from_raw_parts(
                            c"10:20,11:30;".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"10:20,11:30;".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    ))),
                    vec![0],
                )),
                (Stream::IN) | Stream::IN,
            )
        };
        let _dtor_in_ = DestroyGuard::new(&raw mut in_);
        let mut a: std_chrono_duration_long__std_ratio_60__1__ =
            <std_chrono_duration_long__std_ratio_60__1__>::default();
        let mut b: std_chrono_duration_long__std_ratio_60__1__ =
            <std_chrono_duration_long__std_ratio_60__1__>::default();
        let mut comma: libc::c_char = 0 as libc::c_char;
        {
            temporary!(__tmp_603: std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_605: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_604: std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___ = ZeroInitialization::zero_init());
            {
                let _in_: *mut Stream = &mut (*match ((({
                    let _in_: *mut Stream = &mut in_;
                    temporary!(__tmp_603 = parse_366(c"%H:%M".as_ptr(), LvalueRef::bind(&mut a),));
                    operator_shr_353(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_603))
                })
                .as_ptr() as *mut Stream)
                    as *mut Stream,)
                {
                    (__tmp_602,) => {
                        (*__tmp_602).extract(&mut comma);
                        &mut (*__tmp_602)
                    }
                });
                temporary!(
                    __tmp_604 = {
                        temporary!(
                            __tmp_605 = std::slice::from_raw_parts(
                                c"%H:%M".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"%H:%M".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        );
                        parse_380(LvalueRef::bind(&mut __tmp_605), LvalueRef::bind(&mut b))
                    }
                );
                operator_shr_353(LvalueRef::bind(_in_), LvalueRef::bind(&mut __tmp_604))
            }
        };
        match (match (match ((({
            let _out: *mut Stream = &mut (*match ((({
                let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                operator_shl_288(LvalueRef::bind(_out), LvalueRef::bind(&a))
            })
            .as_ptr() as *mut Stream)
                as *mut Stream,)
            {
                (__tmp_609,) => {
                    (*__tmp_609).put(comma);
                    &mut (*__tmp_609)
                }
            });
            operator_shl_288(LvalueRef::bind(_out), LvalueRef::bind(&b))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_608,) => {
                (*__tmp_608).put(' ' as libc::c_char);
                &raw mut (*__tmp_608)
            }
        } as *mut Stream,)
        {
            (__tmp_607,) => {
                (*__tmp_607).put((in_).is_good());
                &raw mut (*__tmp_607)
            }
        } as *mut Stream,)
        {
            (__tmp_606,) => {
                (*__tmp_606).put('\n' as libc::c_char);
            }
        };
        from_stream_338(
            LvalueRef::bind(&mut in_),
            c"!%M".as_ptr(),
            LvalueRef::bind(&mut a),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        {
            temporary!(__tmp_610: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
            assert!(
                ((in_).is_failed())
                    && ({
                        let _a: *const std_chrono_duration_long__std_ratio_60__1__ = &a;
                        temporary!(__tmp_610 = operator_literal_min_123(620_u64,));
                        operator_eq_102(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_610))
                    })
            )
        };
    }
    return 0;
}
pub unsafe fn basic_string_construct_167(
    __return: *mut Vec<libc::c_char>,
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while (first) != (last) {
        'for_body: {
            {
                let mut __tmp_611 = { *first };
                (string).pop();
                (string).push(__tmp_611);
                (string).push(0)
            };
        }
        first.prefix_inc();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_construct_292(
    __return: *mut Vec<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __tmp_612 = {
                    *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *const libc::c_char)
                };
                (string).pop();
                (string).push(__tmp_612);
                (string).push(0)
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_construct_396(
    __return: *mut Vec<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __tmp_613 = {
                    *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut libc::c_char)
                };
                (string).pop();
                (string).push(__tmp_613);
                (string).push(0)
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_append_249(
    self_: LvalueRef<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    return LvalueRef::bind({
        temporary!(__tmp_615: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_616: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_617: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_614: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).append_chars(
                (*temporary!(__tmp_614, {
                    temporary!(
                        __tmp_615,
                        Constructor::construct(&raw mut __tmp_615, ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_616,
                        Constructor::construct(&raw mut __tmp_616, ((last).bind_lvalue_const(),))
                    );
                    temporary!(__tmp_617 = CxxAllocator::zero_init());
                    basic_string_construct_396(
                        &raw mut __tmp_614,
                        ParameterObject::bind(&mut __tmp_615),
                        ParameterObject::bind(&mut __tmp_616),
                        LvalueRef::bind(&mut __tmp_617),
                    )
                }))
                .chars(),
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_insert_184(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut n: usize,
    mut c: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    return LvalueRef::bind({
        temporary!(__tmp_618: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).insert_chars(
                pos,
                (*temporary!(
                    __tmp_618 = vec![c; (n) as usize]
                        .iter()
                        .cloned()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
                ))
                .chars(),
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_insert_185(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut c: libc::c_char,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut pos: usize = {
        temporary!(__tmp_620: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        (match (
            temporary!(__tmp_620 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>,
        ) {
            (__tmp_619,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_619).bind_lvalue_const(),
                );
                __r
            }
        }) as usize
    };
    {
        temporary!(__tmp_621: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).insert_chars(
                pos,
                (*temporary!(
                    __tmp_621 = vec![c; (1_usize) as usize]
                        .iter()
                        .cloned()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
                ))
                .chars(),
            );
        }
    };
    Addition::addition(
        __return,
        (&mut (RandomAccessIterator::Vec((*self_).as_mut_ptr()))).bind_lvalue_const(),
        (&(pos as isize)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn basic_string_convert_168(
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
pub unsafe fn basic_string_operator_PlusEqual_247(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    return LvalueRef::bind({
        let mut __tmp_622 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_623 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts(__tmp_622, __tmp_623).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_append_183(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    return LvalueRef::bind({
        let mut __tmp_624 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_625 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts(__tmp_624, __tmp_625).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn char_traits_eq_161(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_160(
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
pub unsafe fn char_traits_eof_304() -> i32 {
    return -1_i32 as i32;
}
pub unsafe fn char_traits_to_char_type_306(c: LvalueRef<Const<i32>>) -> libc::c_char {
    let c = c.as_ptr() as *const i32;
    return (*c) as libc::c_char;
}
pub unsafe fn char_traits_eq_int_type_305(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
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
    std::cell::LazyCell::force(&*&raw const num_17);
    std::cell::LazyCell::force(&*&raw const den_18);
    std::cell::LazyCell::force(&*&raw const num_19);
    std::cell::LazyCell::force(&*&raw const den_20);
    std::cell::LazyCell::force(&*&raw const num_22);
    std::cell::LazyCell::force(&*&raw const den_23);
    std::cell::LazyCell::force(&*&raw const num_25);
    std::cell::LazyCell::force(&*&raw const den_26);
    std::cell::LazyCell::force(&*&raw const num_28);
    std::cell::LazyCell::force(&*&raw const den_29);
    std::cell::LazyCell::force(&*&raw const num_31);
    std::cell::LazyCell::force(&*&raw const den_32);
    std::cell::LazyCell::force(&*&raw const num_34);
    std::cell::LazyCell::force(&*&raw const den_35);
    std::cell::LazyCell::force(&*&raw const num_36);
    std::cell::LazyCell::force(&*&raw const den_37);
    std::cell::LazyCell::force(&*&raw const num_38);
    std::cell::LazyCell::force(&*&raw const den_39);
    std::cell::LazyCell::force(&*&raw const num_41);
    std::cell::LazyCell::force(&*&raw const den_42);
    std::cell::LazyCell::force(&*&raw const num_43);
    std::cell::LazyCell::force(&*&raw const den_44);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_46);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_47);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_48);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_49);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_50);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_51);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_52);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_53);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_54);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_55);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_56);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_57);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_58);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_59);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_60);
    std::cell::LazyCell::force(&*&raw const ratio_less_v_61);
    std::cell::LazyCell::force(&*&raw const ratio_less_v_63);
    std::cell::LazyCell::force(&*&raw const ratio_less_v_64);
    std::cell::LazyCell::force(&*&raw const treat_as_floating_point_v_75);
    std::cell::LazyCell::force(&*&raw const is_steady_122);
    std::cell::LazyCell::force(&*&raw const in_place_index_125);
    std::cell::LazyCell::force(&*&raw const npos_159);
    std::cell::LazyCell::force(&*&raw const fractional_width_225);
    std::cell::LazyCell::force(&*&raw const fractional_width_226);
    std::cell::LazyCell::force(&*&raw const fractional_width_227);
    std::cell::LazyCell::force(&*&raw const fractional_width_228);
    std::cell::LazyCell::force(&*&raw const January_229);
    std::cell::LazyCell::force(&*&raw const Sunday_230);
    std::cell::LazyCell::force(&*&raw const Monday_231);
    std::cell::LazyCell::force(&*&raw const Thursday_232);
    std::cell::LazyCell::force(&*&raw const __chrono_month_233);
    std::cell::LazyCell::force(&*&raw const __chrono_day_234);
    std::cell::LazyCell::force(&*&raw const __chrono_weekday_235);
    std::cell::LazyCell::force(&*&raw const __chrono_duration_236);
    std::cell::LazyCell::force(&*&raw const __chrono_date_237);
    std::cell::LazyCell::force(&*&raw const __chrono_date_time_238);
    std::cell::LazyCell::force(&*&raw const __chrono_all_239);
    std::cell::LazyCell::force(&*&raw const __has_operator_271);
    std::cell::LazyCell::force(&*&raw const __has_operator_273);
    std::cell::LazyCell::force(&*&raw const __has_operator_274);
    std::cell::LazyCell::force(&*&raw const __has_operator_276);
    std::cell::LazyCell::force(&*&raw const __has_operator_277);
    std::cell::LazyCell::force(&*&raw const __has_operator_279);
    std::cell::LazyCell::force(&*&raw const __has_operator_280);
    std::cell::LazyCell::force(&*&raw const __has_operator_281);
    std::cell::LazyCell::force(&*&raw const __has_operator_282);
    std::cell::LazyCell::force(&*&raw const __has_operator_283);
    std::cell::LazyCell::force(&*&raw const __has_operator_284);
    std::cell::LazyCell::force(&*&raw const __has_operator_285);
    std::cell::LazyCell::force(&*&raw const __has_operator_286);
    std::cell::LazyCell::force(&*&raw const __has_operator_287);
    std::cell::LazyCell::force(&*&raw const none_303);
    std::cell::LazyCell::force(&*&raw const value_327);
    std::cell::LazyCell::force(&*&raw const value_328);
    std::cell::LazyCell::force(&*&raw const value_329);
    std::cell::LazyCell::force(&*&raw const value_330);
    std::cell::LazyCell::force(&*&raw const value_331);
    std::cell::LazyCell::force(&*&raw const value_332);
    std::cell::LazyCell::force(&*&raw const value_333);
    std::cell::LazyCell::force(&*&raw const value_334);
    std::cell::LazyCell::force(&*&raw const value_335);
    std::cell::LazyCell::force(&*&raw const value_336);
    std::cell::LazyCell::force(&*&raw const value_337);
}
