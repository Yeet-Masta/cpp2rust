#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
        (&raw mut (*this).count_).write({ temporary!(__tmp_0: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__ :: count ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = duration_cast_0 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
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
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000__);
        return (*this).count_;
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
        (&raw mut (*this).count_).write({ temporary!(__tmp_1: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000__ :: count ( LvalueRef::bind(& ( * (temporary!(__tmp_1 = duration_cast_1 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
        return (*this).count_;
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1000__ {
        return {
            temporary!(__tmp_2: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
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
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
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
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_3: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_60__1__ :: count ( LvalueRef::bind(& ( * (temporary!(__tmp_3 = duration_cast_2 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__);
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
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
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
        return (*this).count_;
    }
}
impl std_chrono_duration_double__std_ratio_1__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<f64>>) {
        let count = (count.as_ptr() as *const f64);
        (&raw mut (*this).count_).write(((*count) as f64));
    }
}
impl std_chrono_duration_double__std_ratio_1__1__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_4: std_chrono_duration_double__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_double__std_ratio_1__1__ :: count ( LvalueRef::bind(& ( * (temporary!(__tmp_4 = duration_cast_3 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
        let this = (this.as_ptr() as *const std_chrono_duration_double__std_ratio_1__1__);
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
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2 ( this: *mut Self , d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__ ); (&raw mut (*this).since_epoch_).write(( * d ) ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = (this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ ); return ( * this ) . since_epoch_ ;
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
impl std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2 ( this: *mut Self , d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__ ); (&raw mut (*this).since_epoch_).write(( * d ) ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = (this.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ ); return ( * this ) . since_epoch_ ;
} }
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
}
pub unsafe fn duration_cast_4(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_5: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_5 = (if ((1000000000 as i64) == (1_i64)) {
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
        temporary!(__tmp_6: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_6 = (if ((1 as i64) == (1_i64)) {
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
pub unsafe fn duration_cast_1(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    return {
        temporary!(__tmp_7: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_7 = (if ((1 as i64) == (1_i64)) {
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
pub unsafe fn duration_cast_5(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_8: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_8 = (if ((1000 as i64) == (1_i64)) {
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
pub unsafe fn duration_cast_3(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_double__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_9: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_double__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_double__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_9 = (if ((1000 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as f64)
                            * ((1 as i64) as f64))
                    } else {
                        if ((1 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as f64)
                                / ((1000 as i64) as f64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as f64)
                                * ((1 as i64) as f64))
                                / ((1000 as i64) as f64))
                        }
                    } as f64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_6(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_10: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_10 = (if ((1000 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64))
                    } else {
                        if ((1 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1000 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1000000000__::count(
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
pub unsafe fn duration_cast_7(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_3600__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_11: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_3600__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_11 = (if ((3600000000000 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64))
                    } else {
                        if ((1 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((3600000000000 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((3600000000000 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_2(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
    return {
        temporary!(__tmp_12: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_12 = (if ((1 as i64) == (1_i64)) {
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
pub unsafe fn duration_cast_8(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_13: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_13 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1000000 as i64) as i64))
                    } else {
                        if ((1000000 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1000000 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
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
pub unsafe fn operator_add_9(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_15: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_16: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_14: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_14 =
                        ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_15,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                                    &raw mut __tmp_15,
                                    LvalueRef::bind(a)
                                )
                            )))
                        ),)) + (std_chrono_duration_long__std_ratio_1__1000__::count(
                            LvalueRef::bind(&(*(temporary!(__tmp_16 = (*b))))),
                        )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_10(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_18: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_19: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_17: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_17 = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_18 = (*a))))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_19 = (*b))))),
                    )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_div_11(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> i64 {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__);
    return {
        temporary!(__tmp_20: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_21: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
            &(*(temporary!(
                __tmp_20,
                std_chrono_duration_long__std_ratio_60__1__::constructor_4_2(
                    &raw mut __tmp_20,
                    LvalueRef::bind(a)
                )
            ))),
        ))) / (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_21 = (*b)))),
        ))))
    };
}
pub unsafe fn operator_lt_12(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_22: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_23: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
            &(*(temporary!(
                __tmp_22,
                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                    &raw mut __tmp_22,
                    LvalueRef::bind(a)
                )
            ))),
        ))) < (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_23 = (*b)))),
        ))))
    };
}
pub unsafe fn operator_lt_13(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_24: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_25: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        ((std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_24 = (*a)))),
        ))) < (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_25 = (*b)))),
        ))))
    };
}
pub unsafe fn operator_gt_14(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    return ({
        let _a: *const std_chrono_duration_long__std_ratio_1__1__ = b;
        operator_lt_12(LvalueRef::bind(_a), LvalueRef::bind(a))
    });
}
pub unsafe fn operator_le_15(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return !({
        let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = b;
        operator_lt_13(LvalueRef::bind(_a), LvalueRef::bind(a))
    });
}
pub unsafe fn operator_sub_16(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = (a.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    let b = (b.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    return {
        temporary!(__tmp_26: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_27: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_26 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ :: time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_27 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ :: time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_sub_10(
                LvalueRef::bind(&mut __tmp_26),
                LvalueRef::bind(&mut __tmp_27),
            )
        })
    };
}
pub unsafe fn __read_clock_17(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let mut time: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime((id), (&mut time as *mut ::libc::timespec));
    return {
        temporary!(__tmp_28: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_28 = (((time.tv_sec as i64) * (1000000000_i64)) + (time.tv_nsec))
                )),
            );
            __v
        }
    };
}
pub static mut is_steady_18: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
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
            temporary!(__tmp_29: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_29 = __read_clock_17 ( libc::CLOCK_REALTIME , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t = (t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
        return {
            temporary!(__tmp_31: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_30: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_30 = ({
                        temporary!(__tmp_31 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ :: time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) );
                        duration_cast_4(LvalueRef::bind(&mut __tmp_31))
                    })
                ))),
            )) as ::libc::time_t)
        };
    }    pub unsafe fn from_time_t ( mut t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_33: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_32: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_32, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_32, LvalueRef::bind(temporary!(__tmp_33, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_33, LvalueRef::bind(& *(&raw const t ).cast::<i64>() )) ) )) ) )) ;
                __v
            }
        };
    }
}
pub static mut is_steady_19: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_steady_clock {
    __empty: u8,
}
impl std_chrono_steady_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_34: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_34 = __read_clock_17 ( libc::CLOCK_MONOTONIC , ) ) )) ;
                __v
            }
        };
    }
}
pub unsafe fn operator_literal_h_20(mut n: u64) -> std_chrono_duration_long__std_ratio_3600__1__ {
    return {
        temporary!(__tmp_35: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_3600__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_35 = (n as i64))),
            );
            __v
        }
    };
}
pub unsafe fn operator_literal_min_21(mut n: u64) -> std_chrono_duration_long__std_ratio_60__1__ {
    return {
        temporary!(__tmp_36: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_36 = (n as i64))),
            );
            __v
        }
    };
}
pub unsafe fn operator_literal_s_22(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1__ {
    return {
        temporary!(__tmp_37: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_37 = (n as i64))),
            );
            __v
        }
    };
}
pub unsafe fn operator_literal_ms_23(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1000__ {
    return {
        temporary!(__tmp_38: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_38 = (n as i64))),
            );
            __v
        }
    };
}
pub unsafe fn sleep_for_24(time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>) {
    let time = (time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    if {
        temporary!(__tmp_39: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        ({
            let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = time;
            temporary!(__tmp_39 = std_chrono_duration_long__std_ratio_1__1000__::zero());
            operator_le_15(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_39))
        })
    } {
        return;
    }
    let ns: std_chrono_duration_long__std_ratio_1__1000000000__ =
        duration_cast_8(LvalueRef::bind(time));
    let mut left: ::libc::timespec = std::mem::zeroed();
    left.tv_sec = (((std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
        &raw const ns,
    ))) / (1000000000_i64)) as ::libc::time_t);
    left.tv_nsec = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
        &raw const ns,
    ))) % (1000000000_i64));
    'loop_: while ((libc::nanosleep(
        ((&mut left as *mut ::libc::timespec).cast_const()),
        (&mut left as *mut ::libc::timespec),
    )) != (0))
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
        temporary!(__tmp_40: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_41: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_40 = operator_literal_s_22(2_u64,));
            temporary!(__tmp_41 = operator_literal_ms_23(5_u64,));
            operator_add_9(
                LvalueRef::bind(&mut __tmp_40),
                LvalueRef::bind(&mut __tmp_41),
            )
        })
    };
    libc::printf(
        c"%ld\n".as_ptr() as *const libc::c_char,
        (std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(&raw const ms))
            as i64),
    );
    let mut s: std_chrono_duration_long__std_ratio_1__1__ = duration_cast_5(LvalueRef::bind(&ms));
    libc::printf(
        c"%ld %d\n".as_ptr() as *const libc::c_char,
        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(&raw const s)) as i64),
        (({
            let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = &ms;
            operator_gt_14(LvalueRef::bind(_a), LvalueRef::bind(&s))
        }) as i32),
    );
    object!(
        f,
        std_chrono_duration_double__std_ratio_1__1__::constructor_4_2(LvalueRef::bind(&ms))
    );
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        (std_chrono_duration_double__std_ratio_1__1__::count(LvalueRef::bind(&raw const f))),
    );
    {
        temporary!(__tmp_42: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_42 = operator_literal_ms_23(1_u64,));
            sleep_for_24(LvalueRef::bind(&mut __tmp_42))
        })
    };
    let mut dt: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_43: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_43 = std_chrono_steady_clock::now());
            operator_sub_16(LvalueRef::bind(&mut __tmp_43), LvalueRef::bind(&t0))
        })
    };
    {
        temporary!(__tmp_44: std_chrono_duration_long__std_ratio_1__1000000__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (((std_chrono_duration_long__std_ratio_1__1000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_44 = duration_cast_6(LvalueRef::bind(&dt),)))),
            ))) >= (1000_i64)) as i32),
        )
    };
    let mut now: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_45: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ :: time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_45 = std_chrono_system_clock::now ( ) ) ) ) ) , )
    };
    {
        temporary!(__tmp_46: std_chrono_duration_long__std_ratio_3600__1__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_46 = duration_cast_7(LvalueRef::bind(&now),)))),
            ))) > (400000_i64)) as i32),
        )
    };
    {
        temporary!(__tmp_47: std_chrono_duration_long__std_ratio_3600__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_48: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%ld\n".as_ptr() as *const libc::c_char,
            (({
                temporary!(__tmp_47 = operator_literal_h_20(1_u64,));
                temporary!(__tmp_48 = operator_literal_min_21(1_u64,));
                operator_div_11(
                    LvalueRef::bind(&mut __tmp_47),
                    LvalueRef::bind(&mut __tmp_48),
                )
            }) as i64),
        )
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const is_steady_18);
    std::cell::LazyCell::force(&*&raw const is_steady_19);
}
