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
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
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
        let _noexcept = ::libcc2rs::NoExcept::new();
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
pub struct std_chrono_duration_long__std_ratio_1__1000__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
        return (*this).count_;
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1000__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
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
pub struct std_chrono_duration_long__std_ratio_1__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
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
pub struct std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__ ); (&raw mut (*this).since_epoch_).write(( * d ) ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = (this.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ ); return ( * this ) . since_epoch_ ;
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
pub unsafe fn duration_cast_2(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_4: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_4 = (if ((1000000000 as i64) == (1_i64)) {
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
        temporary!(__tmp_5: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_5 = (if ((1 as i64) == (1_i64)) {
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
pub unsafe fn duration_cast_3(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_6: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_6 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64))
                    } else {
                        if ((1 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1000000000__::count(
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
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_7: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_7 = (if ((1 as i64) == (1_i64)) {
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
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
pub unsafe fn operator_add_4(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_9: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_10: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_8: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_8 = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_9 = (*a))))),
                    )) + (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_10 = (*b))))),
                    )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_5(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_12: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_13: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_11: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_11 = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_12 = (*a))))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_13 = (*b))))),
                    )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_cmp_6(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_14: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_15: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_14 = (*a)))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_15 = (*b)))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_7(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_16: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_17: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_16 = (*a)))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_17 = (*b)))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_8(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_18: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_19: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_18 = (*a)))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_19,
                    std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_3(
                        &raw mut __tmp_19,
                        LvalueRef::bind(b)
                    )
                ))),
            ))),
        ))
    };
}
pub unsafe fn ceil_9(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    let mut t: std_chrono_duration_long__std_ratio_1__1000000000__ =
        duration_cast_1(LvalueRef::bind(d));
    if libcc2rs::is_lt(
        ({
            let _a: *const std_chrono_duration_long__std_ratio_1__1000000000__ = &t;
            operator_cmp_8(LvalueRef::bind(_a), LvalueRef::bind(d))
        }),
    ) {
        return {
            temporary!(__tmp_20: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_20 = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const t),
                        )) + (1_i64))
                    )),
                );
                __v
            }
        };
    }
    return t;
}pub unsafe fn operator_add_10 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = (t.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_22: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_21: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_21 = ( { temporary!(__tmp_22 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_4 ( LvalueRef ::bind ( & mut __tmp_22 ) , LvalueRef ::bind ( d ) , ) } ) ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_11(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = (a.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    let b = (b.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    return {
        temporary!(__tmp_23: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_24: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_23 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_24 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_sub_5(
                LvalueRef::bind(&mut __tmp_23),
                LvalueRef::bind(&mut __tmp_24),
            )
        })
    };
}
pub unsafe fn operator_cmp_12(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    let b = (b.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    return {
        temporary!(__tmp_25: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_26: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_25 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_26 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_cmp_6(
                LvalueRef::bind(&mut __tmp_25),
                LvalueRef::bind(&mut __tmp_26),
            )
        })
    };
}
pub unsafe fn __read_clock_13(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let mut time: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime((id), (&mut time as *mut ::libc::timespec));
    return {
        temporary!(__tmp_27: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_27 = (((time.tv_sec as i64) * (1000000000_i64)) + (time.tv_nsec))
                )),
            );
            __v
        }
    };
}
pub static mut is_steady_14: libcc2rs::LazyStatic<bool> =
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
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_28: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_28 = __read_clock_13 ( libc::CLOCK_REALTIME , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let t = (t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
        return {
            temporary!(__tmp_30: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_29: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_29 = ({
                        temporary!(__tmp_30 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) );
                        duration_cast_2(LvalueRef::bind(&mut __tmp_30))
                    })
                ))),
            )) as ::libc::time_t)
        };
    }    pub unsafe fn from_time_t ( mut t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_32: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_31: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_31, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_31, LvalueRef::bind(temporary!(__tmp_32, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_32, LvalueRef::bind(& *(&raw const t ).cast::<i64>() )) ) )) ) )) ;
                __v
            }
        };
    }
}
pub static mut is_steady_15: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { true });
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
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_33: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_33 = __read_clock_13 ( libc::CLOCK_MONOTONIC , ) ) )) ;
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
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
            std_exception::what(LvalueRef::bind((__this.as_ptr() as *const std_exception)))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_exception) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = (this.as_ptr() as *mut std_exception);
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = (_a0.as_ptr() as *const std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_exception);
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_exception);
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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn __cpp2rust_invoke_memfun_deref_16(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<W>, i32, LvalueRef<i32>)>>>,
    object: RvalueRef<*mut W>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<*mut i32>,
) {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<W>, i32, LvalueRef<i32>)>>);
    let object = (object.as_ptr() as *mut *mut W);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut *mut i32);
    (*f).call(
        LvalueRef::bind(&mut (*(*object))),
        (*args_2),
        LvalueRef::bind((*args_3)),
    );
    return;
}
pub unsafe fn __invoke_17(f: RvalueRef<FnPtr<fn()>>) {
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_18(f: RvalueRef<FnPtr<fn()>>) {
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_19(f: RvalueRef<FnPtr<fn()>>) {
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_20(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<W>, i32, LvalueRef<i32>)>>>,
    args_1: RvalueRef<*mut W>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<*mut i32>,
) {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<W>, i32, LvalueRef<i32>)>>);
    let args_1 = (args_1.as_ptr() as *mut *mut W);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut *mut i32);
    {
        {
            {
                __cpp2rust_invoke_memfun_deref_16(
                    RvalueRef::bind(f),
                    RvalueRef::bind(args_1),
                    RvalueRef::bind(args_2),
                    RvalueRef::bind(args_3),
                );
                return;
            }
        }
    }
}
pub unsafe fn __invoke_21(f: RvalueRef<FnPtr<fn()>>) {
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_22(
    f: RvalueRef<FnPtr<fn(LvalueRef<std_mutex>, LvalueRef<std_mutex>)>>,
    args_1: LvalueRef<std_mutex>,
    args_2: LvalueRef<std_mutex>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<std_mutex>, LvalueRef<std_mutex>)>);
    let args_1 = (args_1.as_ptr() as *mut std_mutex);
    let args_2 = (args_2.as_ptr() as *mut std_mutex);
    {
        ({
            let _mutexes_0: *mut std_mutex = args_1;
            let _mutexes_1: *mut std_mutex = args_2;
            (*f).call(LvalueRef::bind(_mutexes_0), LvalueRef::bind(_mutexes_1))
        });
        return;
    }
}
pub unsafe fn __invoke_23(f: RvalueRef<FnPtr<fn()>>) {
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    {
        (*f).call();
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: u8,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_24 {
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
    pub __value32: anon_24,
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
pub struct __pthread_rwlock_arch_t {
    pub __readers: u32,
    pub __writers: u32,
    pub __wrphase_futex: u32,
    pub __writers_futex: u32,
    pub __pad3: u32,
    pub __pad4: u32,
    pub __cur_writer: i32,
    pub __shared: i32,
    pub __rwelision: i8,
    pub __pad1: [u8; 7],
    pub __pad2: u64,
    pub __flags: u32,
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
pub struct std_allocator_arg_t {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<std_mutex>,
        rest: LvalueRef<std_mutex>,
    ) {
        let first = (first.as_ptr() as *mut std_mutex);
        let rest = (rest.as_ptr() as *mut std_mutex);
        std___cpp2rust_tuple_elements_1__std_mutex_ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__std_mutex_ref_,
    pub element: *mut std_mutex,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std_mutex_ref_>
    for std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__std_mutex_ref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__std_mutex_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_>
    for std___cpp2rust_tuple_elements_1__std_mutex_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__std_mutex_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_)
    }
}
impl std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_ {}
impl std___cpp2rust_tuple_elements_1__std_mutex_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<std_mutex>,
    ) {
        let first = (first.as_ptr() as *mut std_mutex);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__std_mutex_ref_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: *mut std_mutex,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__std_mutex_ref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__std_mutex_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__std_mutex_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__std_mutex_ref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__std_mutex_ref_, __base)
            as *mut std___cpp2rust_tuple_elements_1__std_mutex_ref_)
    }
}
impl std___cpp2rust_tuple_elements_1__std_mutex_ref_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_2_ { __empty: 0 } }
    }
}
impl std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<*mut W>,
        rest_2: RvalueRef<i32>,
        rest_3: RvalueRef<*mut i32>,
    ) {
        let first = (first.as_ptr() as *mut *mut W);
        let rest_2 = (rest_2.as_ptr() as *mut i32);
        let rest_3 = (rest_3.as_ptr() as *mut *mut i32);
        std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest_2),
            RvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__ {
    pub __base: std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__,
    pub element: *mut W,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__,
    ) -> *mut std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__,
    ) -> *mut std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__,
    ) -> *mut std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__ {
        (base_ptr!(__p, __base.__base)
            as *mut std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__,
    ) -> *mut std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__,
            __base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__)
    }
}
impl std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__);
        std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<*mut i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut *mut i32);
        std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__ {
    pub __base: std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__,
    ) -> *mut std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__,
    ) -> *mut std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__,
            __base
        ) as *mut std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__)
    }
}
impl std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__);
        std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<*mut i32>,
    ) {
        let first = (first.as_ptr() as *mut *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__ {
    pub __base: std___cpp2rust_tuple_elements_3_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__,
            __base
        ) as *mut std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__)
    }
}
impl std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write((*_a0).element);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_3_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_3_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_3_ { __empty: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1__2_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_25(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>,
) -> LvalueRef<*mut W> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_26(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_27(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>,
) -> LvalueRef<*mut i32> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_28(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_>,
) -> LvalueRef<std_mutex> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_29(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_mutex_ref_>,
) -> LvalueRef<std_mutex> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_mutex_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_30(
    elements: LvalueRef<
        Const<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>,
    >,
) -> LvalueRef<Const<*mut W>> {
    let elements = (elements.as_ptr()
        as *const std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_31(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr()
        as *const std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_32(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>>,
) -> LvalueRef<Const<*mut i32>> {
    let elements =
        (elements.as_ptr() as *const std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__);
    return LvalueRef::bind(&(*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_tuple__ {
    __empty: u8,
}
impl std_tuple__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = (this.as_ptr() as *mut std_tuple__);
        let _a0 = (_a0.as_ptr() as *mut std_tuple__);
    }
}
impl Default for std_tuple__ {
    fn default() -> Self {
        unsafe { std_tuple__ { __empty: 0 } }
    }
}
impl std_tuple_std_mutex_ref__std_mutex_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<std_mutex>,
        values_1: LvalueRef<std_mutex>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut std_mutex);
        let values_1 = (values_1.as_ptr() as *mut std_mutex);
        std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std_mutex_ref__std_mutex_ref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_,
}
impl std_tuple_W_ptr__int__std_reference_wrapper_int__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<*mut W>,
        values_1: RvalueRef<i32>,
        values_2: RvalueRef<*mut i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut *mut W);
        let values_1 = (values_1.as_ptr() as *mut i32);
        let values_2 = (values_2.as_ptr() as *mut *mut i32);
        std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_W_ptr__int__std_reference_wrapper_int__ {
    pub __elements: std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__,
}
impl std_tuple_W_ptr__int__std_reference_wrapper_int__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_W_ptr__int__std_reference_wrapper_int__);
        std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
    unsafe fn __assign_28_struct_W_ptr_int_class_std_reference_wrapper_int__0_1_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_W_ptr__int__std_reference_wrapper_int__>>,
        mut _a1: std___cpp2rust_indices_0__1__2_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_W_ptr__int__std_reference_wrapper_int__);
        let other = (other.as_ptr() as *const std_tuple_W_ptr__int__std_reference_wrapper_int__);
        {
            (*((__cpp2rust_element_25(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut *mut W)) = (*((__cpp2rust_element_30(LvalueRef::bind(&(*other).__elements)))
                .as_ptr() as *const *mut W));
            {
                (*((__cpp2rust_element_26(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                    as *mut i32)) =
                    (*((__cpp2rust_element_31(LvalueRef::bind(&(*other).__elements.__base)))
                        .as_ptr() as *const i32));
                (*((__cpp2rust_element_27(LvalueRef::bind(&mut (*this).__elements.__base.__base)))
                    .as_ptr() as *mut *mut i32)) =
                    (*((__cpp2rust_element_32(LvalueRef::bind(&(*other).__elements.__base.__base)))
                        .as_ptr() as *const *mut i32))
            }
        };
    }
    unsafe fn __assign_moved_29_struct_W_ptr_int_class_std_reference_wrapper_int__0_1_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__>,
        mut _a1: std___cpp2rust_indices_0__1__2_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_W_ptr__int__std_reference_wrapper_int__);
        let other = (other.as_ptr() as *mut std_tuple_W_ptr__int__std_reference_wrapper_int__);
        {
            (*((__cpp2rust_element_25(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut *mut W)) =
                (*((__cpp2rust_element_25(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut *mut W));
            {
                (*((__cpp2rust_element_26(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                    as *mut i32)) =
                    (*((__cpp2rust_element_26(LvalueRef::bind(&mut (*other).__elements.__base)))
                        .as_ptr() as *mut i32));
                (*((__cpp2rust_element_27(LvalueRef::bind(&mut (*this).__elements.__base.__base)))
                    .as_ptr() as *mut *mut i32)) = (*((__cpp2rust_element_27(LvalueRef::bind(
                    &mut (*other).__elements.__base.__base,
                )))
                .as_ptr() as *mut *mut i32))
            }
        };
    }
}
impl CopyAssignable for std_tuple_W_ptr__int__std_reference_wrapper_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_W_ptr__int__std_reference_wrapper_int__>>,
    ) -> LvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__> {
        let this = (this.as_ptr() as *mut std_tuple_W_ptr__int__std_reference_wrapper_int__);
        let other = (other.as_ptr() as *const std_tuple_W_ptr__int__std_reference_wrapper_int__);
        std_tuple_W_ptr__int__std_reference_wrapper_int__::__assign_28_struct_W_ptr_int_class_std_reference_wrapper_int__0_1_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1__2_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_tuple_W_ptr__int__std_reference_wrapper_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__>,
    ) -> LvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__> {
        let this = (this.as_ptr() as *mut std_tuple_W_ptr__int__std_reference_wrapper_int__);
        let other = (other.as_ptr() as *mut std_tuple_W_ptr__int__std_reference_wrapper_int__);
        std_tuple_W_ptr__int__std_reference_wrapper_int__::__assign_moved_29_struct_W_ptr_int_class_std_reference_wrapper_int__0_1_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1__2_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn get_33(
    t: LvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__>,
) -> LvalueRef<*mut W> {
    let t = (t.as_ptr() as *mut std_tuple_W_ptr__int__std_reference_wrapper_int__);
    return LvalueRef::bind(
        ((__cpp2rust_element_25(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut *mut W),
    );
}
pub unsafe fn get_34(
    t: LvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_W_ptr__int__std_reference_wrapper_int__);
    return LvalueRef::bind(
        ((__cpp2rust_element_26(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_35(
    t: LvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__>,
) -> LvalueRef<*mut i32> {
    let t = (t.as_ptr() as *mut std_tuple_W_ptr__int__std_reference_wrapper_int__);
    return LvalueRef::bind(
        ((__cpp2rust_element_27(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut *mut i32),
    );
}
pub unsafe fn get_36(
    t: LvalueRef<std_tuple_std_mutex_ref__std_mutex_ref_>,
) -> LvalueRef<std_mutex> {
    let t = (t.as_ptr() as *mut std_tuple_std_mutex_ref__std_mutex_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_28(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut std_mutex),
    );
}
pub unsafe fn get_37(
    t: LvalueRef<std_tuple_std_mutex_ref__std_mutex_ref_>,
) -> LvalueRef<std_mutex> {
    let t = (t.as_ptr() as *mut std_tuple_std_mutex_ref__std_mutex_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_29(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std_mutex),
    );
}
pub unsafe fn __cpp2rust_apply_38(
    f: RvalueRef<FnPtr<fn(LvalueRef<std_mutex>, LvalueRef<std_mutex>)>>,
    t: LvalueRef<std_tuple_std_mutex_ref__std_mutex_ref_>,
    mut _a2: std___cpp2rust_indices_0__1_,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<std_mutex>, LvalueRef<std_mutex>)>);
    let t = (t.as_ptr() as *mut std_tuple_std_mutex_ref__std_mutex_ref_);
    ({
        let _args_1: *mut std_mutex = ((get_36(LvalueRef::bind(t))).as_ptr() as *mut std_mutex);
        let _args_2: *mut std_mutex = ((get_37(LvalueRef::bind(t))).as_ptr() as *mut std_mutex);
        __invoke_22(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
    return;
}
pub unsafe fn apply_39(
    f: RvalueRef<FnPtr<fn(LvalueRef<std_mutex>, LvalueRef<std_mutex>)>>,
    t: LvalueRef<std_tuple_std_mutex_ref__std_mutex_ref_>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<std_mutex>, LvalueRef<std_mutex>)>);
    let t = (t.as_ptr() as *mut std_tuple_std_mutex_ref__std_mutex_ref_);
    __cpp2rust_apply_38(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_40(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_41(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return (Box::leak(Box::new(std::mem::replace((&mut (*args)), vec![0])))
            as *mut Vec<libc::c_char>);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_42(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: LvalueRef<Const<(i32, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args = (args.as_ptr() as *const (i32, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_43(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args = (args.as_ptr() as *mut (i32, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_44(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return (Box::leak(Box::new((*args).clone())) as *mut Vec<libc::c_char>);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_45(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return __cpp2rust_new_node_41(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_46(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return __cpp2rust_new_node_44(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_47(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_48(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_49(
    __return: *mut CxxAllocator<(i32, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_50(
    __return: *mut CxxAllocator<Vec<libc::c_char>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_51(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_52(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_53(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_54(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_55(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_56(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_57(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_58(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_59(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
pub static mut memory_order_seq_cst_60: libcc2rs::LazyStatic<std_memory_order> =
    libcc2rs::LazyStatic::new(|| unsafe { std_memory_order_seq_cst });
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<bool>) {
        let value = (value.as_ptr() as *mut bool);
        std___cpp2rust_atomic_object_bool_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub __base: std___cpp2rust_atomic_object_bool_,
}
impl Upcast<std___cpp2rust_atomic_object_bool_>
    for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
    ) -> *mut std___cpp2rust_atomic_object_bool_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_bool_)
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>
    for std___cpp2rust_atomic_object_bool_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_bool_,
    ) -> *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
            __base
        ) as *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__)
    }
}
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__);
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_bool_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn store(this: LvalueRef<Self>, mut value: bool, mut _a1: std_memory_order) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__);
        ::libcc2rs::atomic_store_unsafe(
            std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            value,
        );
    }
}
impl Default for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
                __base: <std___cpp2rust_atomic_object_bool_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_bool_ {
    value_: bool,
}
impl std___cpp2rust_atomic_object_bool_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<bool>) {
        let value = (value.as_ptr() as *mut bool);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut bool {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_bool_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut bool);
    }
}
impl Default for std___cpp2rust_atomic_object_bool_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_bool_ { value_: false } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_bool_ {
    pub __base: std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
}
impl Upcast<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>
    for std_atomic_bool_
{
    unsafe fn upcast(
        __p: *mut std_atomic_bool_,
    ) -> *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__)
    }
}
impl Downcast<std_atomic_bool_>
    for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
    ) -> *mut std_atomic_bool_ {
        (derived_ptr!(__p, std_atomic_bool_, __base) as *mut std_atomic_bool_)
    }
}
impl Upcast<std___cpp2rust_atomic_object_bool_> for std_atomic_bool_ {
    unsafe fn upcast(__p: *mut std_atomic_bool_) -> *mut std___cpp2rust_atomic_object_bool_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_bool_)
    }
}
impl Downcast<std_atomic_bool_> for std___cpp2rust_atomic_object_bool_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_bool_) -> *mut std_atomic_bool_ {
        (derived_ptr!(__p, std_atomic_bool_, __base.__base) as *mut std_atomic_bool_)
    }
}
impl std_atomic_bool_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: bool) {
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
}
impl Default for std_atomic_bool_ {
    fn default() -> Self {
        unsafe {
            std_atomic_bool_ { __base : <std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ >::default() , }
        }
    }
}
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_runtime_error,
                    __base
                ) as *const std_runtime_error),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_runtime_error), __base)
                as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_runtime_error {
    unsafe fn upcast(__p: *mut std_runtime_error) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_runtime_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_runtime_error {
        (derived_ptr!(__p, std_runtime_error, __base) as *mut std_runtime_error)
    }
}
impl Polymorphic for std_runtime_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_runtime_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = (this.as_ptr() as *mut std_runtime_error);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                (what),
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_runtime_error);
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_runtime_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_runtime_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace((&mut (*_a0).__what), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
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
            if __type == ::std::any::TypeId::of::<std_error_category>() {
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
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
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
impl Polymorphic for std_error_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_error_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_error_category {
    unsafe fn delete_virtual(__p: *mut std_error_category) {
        let __p = (__p as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    unsafe fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = (this.as_ptr() as *mut std_error_category);
        let __p = (__p as *mut std_error_category);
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
        let this = (this.as_ptr() as *const std_error_category);
        let other = (other.as_ptr() as *const std_error_category);
        return ((this) == (other));
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_error_category);
        let other = (other.as_ptr() as *const std_error_category);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(this), &(other)));
    }
}
impl std_error_condition {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_errc) {
        this.write({
            temporary!(__tmp_34: std_error_condition = ZeroInitialization::zero_init());
            (*(temporary!(__tmp_34 = make_error_condition_62(e,))))
        });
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
        let category = (category.as_ptr() as *const std_error_category);
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write((category));
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = (this.as_ptr() as *mut std_error_condition);
        let category = (category.as_ptr() as *const std_error_category);
        (*this).value_ = value;
        (*this).category_ = (category);
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_error_condition);
        std_error_condition::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind(((generic_category_63()).as_ptr() as *const std_error_category)),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_error_condition);
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = (this.as_ptr() as *const std_error_condition);
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_error_condition);
        ({
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        });
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_error_condition);
        return (((*this).value_) != (0));
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        unsafe {
            std_error_condition {
                value_: 0,
                category_: ((generic_category_63()).as_ptr() as *const std_error_category),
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
        let category = (category.as_ptr() as *const std_error_category);
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write((category));
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = (this.as_ptr() as *mut std_error_code);
        let category = (category.as_ptr() as *const std_error_category);
        (*this).value_ = value;
        (*this).category_ = (category);
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_error_code);
        std_error_code::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind(((system_category_64()).as_ptr() as *const std_error_category)),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_error_code);
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = (this.as_ptr() as *const std_error_code);
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = (this.as_ptr() as *const std_error_code);
        return ({
            let _code: i32 = (*this).value_;
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                _code,
            )
        });
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_error_code);
        ({
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        });
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_error_code);
        return (((*this).value_) != (0));
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_64()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn make_error_condition_62(mut e: std_errc) -> std_error_condition {
    return {
        let mut __v: std_error_condition = ZeroInitialization::zero_init();
        std_error_condition::constructor_2(
            &raw mut __v,
            (e as i32),
            LvalueRef::bind(((generic_category_63()).as_ptr() as *const std_error_category)),
        );
        __v
    };
}
pub unsafe fn operator_eq_65(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = (a.as_ptr() as *const std_error_condition);
    let b = (b.as_ptr() as *const std_error_condition);
    return ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            ((std_error_condition::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category);
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_condition::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_condition::value(LvalueRef::bind(&raw const (*b)))));
}
pub unsafe fn operator_eq_66(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = (a.as_ptr() as *const std_error_code);
    let b = (b.as_ptr() as *const std_error_condition);
    return ({
        let __object = &raw const (*((std_error_code::category(LvalueRef::bind(&raw const (*a))))
            .as_ptr() as *const std_error_category));
        let _code: i32 = std_error_code::value(LvalueRef::bind(&raw const (*a)));
        std_error_category::equivalent_8_virtual(
            LvalueRef::bind(__object),
            _code,
            LvalueRef::bind(b),
        )
    }) || ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*b),
        )))
        .as_ptr() as *const std_error_category));
        let _condition: i32 = std_error_condition::value(LvalueRef::bind(&raw const (*b)));
        std_error_category::equivalent_9_virtual(
            LvalueRef::bind(__object),
            LvalueRef::bind(a),
            _condition,
        )
    });
}
impl std_error_category {
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = (this.as_ptr() as *const std_error_category);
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
        let this = (this.as_ptr() as *const std_error_category);
        let condition = (condition.as_ptr() as *const std_error_condition);
        return {
            temporary!(__tmp_35: std_error_condition = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_35 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_65(LvalueRef::bind(&mut __tmp_35), LvalueRef::bind(condition))
            })
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = (this.as_ptr() as *const std_error_category);
        let code = (code.as_ptr() as *const std_error_code);
        return (std_error_category::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(
                ((std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category),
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
            let __p = (derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return (base_ptr!(__p, __base) as *mut std_error_category).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_generic_category::name(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_error_category),
                    std___cpp2rust_generic_category,
                    __base
                ) as *const std___cpp2rust_generic_category),
            ))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_generic_category,
                        __base
                    ) as *const std___cpp2rust_generic_category),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_generic_category),
                __base
            ) as *const std_error_category),
        ))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_generic_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
            __a1,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_generic_category {
    unsafe fn upcast(__p: *mut std___cpp2rust_generic_category) -> *mut std_error_category {
        (base_ptr!(__p, __base) as *mut std_error_category)
    }
}
impl Downcast<std___cpp2rust_generic_category> for std_error_category {
    unsafe fn downcast(__p: *mut std_error_category) -> *mut std___cpp2rust_generic_category {
        (derived_ptr!(__p, std___cpp2rust_generic_category, __base)
            as *mut std___cpp2rust_generic_category)
    }
}
impl Polymorphic for std___cpp2rust_generic_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_generic_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_generic_category) {
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_generic_category);
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std___cpp2rust_generic_category);
        return c"generic".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = (this.as_ptr() as *const std___cpp2rust_generic_category);
        __return.write({
            let mut __tmp_36 = { (libc::strerror((code))).cast_const() };
            std::slice::from_raw_parts(
                (__tmp_36),
                (0..).take_while(|&i| *(__tmp_36).add(i) != 0).count() + 1,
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
            let __p = (derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return (base_ptr!(__p, __base) as *mut std_error_category).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_system_category::name(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_error_category),
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
            ))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_system_category,
                        __base
                    ) as *const std___cpp2rust_system_category),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_system_category,
                        __base
                    ) as *const std___cpp2rust_system_category),
                ),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_system_category),
                __base
            ) as *const std_error_category),
        ))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_system_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_system_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_system_category {
    unsafe fn upcast(__p: *mut std___cpp2rust_system_category) -> *mut std_error_category {
        (base_ptr!(__p, __base) as *mut std_error_category)
    }
}
impl Downcast<std___cpp2rust_system_category> for std_error_category {
    unsafe fn downcast(__p: *mut std_error_category) -> *mut std___cpp2rust_system_category {
        (derived_ptr!(__p, std___cpp2rust_system_category, __base)
            as *mut std___cpp2rust_system_category)
    }
}
impl Polymorphic for std___cpp2rust_system_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_system_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_system_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_system_category) {
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_system_category);
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std___cpp2rust_system_category);
        return c"system".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = (this.as_ptr() as *const std___cpp2rust_system_category);
        __return.write({
            let mut __tmp_37 = { (libc::strerror((code))).cast_const() };
            std::slice::from_raw_parts(
                (__tmp_37),
                (0..).take_while(|&i| *(__tmp_37).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = (this.as_ptr() as *const std___cpp2rust_system_category);
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(
                &raw mut __v,
                code,
                LvalueRef::bind(((generic_category_63()).as_ptr() as *const std_error_category)),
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
pub unsafe fn generic_category_63() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_67);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_67)).__base);
}
pub unsafe fn system_category_64() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_68);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_68)).__base);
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
                (derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_runtime_error,
                    __base
                ) as *const std_runtime_error),
            ))
        },
    };
}
impl Upcast<std_runtime_error> for std_system_error {
    unsafe fn upcast(__p: *mut std_system_error) -> *mut std_runtime_error {
        (base_ptr!(__p, __base) as *mut std_runtime_error)
    }
}
impl Downcast<std_system_error> for std_runtime_error {
    unsafe fn downcast(__p: *mut std_runtime_error) -> *mut std_system_error {
        (derived_ptr!(__p, std_system_error, __base) as *mut std_system_error)
    }
}
impl Upcast<std_exception> for std_system_error {
    unsafe fn upcast(__p: *mut std_system_error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_system_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_system_error {
        (derived_ptr!(__p, std_system_error, __base.__base) as *mut std_system_error)
    }
}
impl Polymorphic for std_system_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_system_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_system_error {
    unsafe fn delete_virtual(__p: *mut std_system_error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = (this.as_ptr() as *mut std_system_error);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_error_code) {
        {
            temporary!(__tmp_38: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_38,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_38,)
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut code: std_error_code,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        {
            temporary!(__tmp_40: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_39: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_39 = {
                        let mut __s = ({
                            let mut __tmp2 = ((*what).clone());
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                (c": ".as_ptr()),
                                (0..).position(|i| *(c": ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        });
                        __s.append_chars(
                            (*temporary!(
                                __tmp_40,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_40,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_41: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_41 = std::slice::from_raw_parts(
                        (what),
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = (category.as_ptr() as *const std_error_category);
        std_system_error::constructor_1(this, {
            let mut __v: std_error_code = ZeroInitialization::zero_init();
            std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
            __v
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let category = (category.as_ptr() as *const std_error_category);
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_system_error::constructor_2(
            this,
            {
                let mut __v: std_error_code = ZeroInitialization::zero_init();
                std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                __v
            },
            LvalueRef::bind(what),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = (category.as_ptr() as *const std_error_category);
        {
            temporary!(__tmp_42: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_42 = std::slice::from_raw_parts(
                        (what),
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = (this.as_ptr() as *const std_system_error);
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_system_error);
        std_runtime_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_system_error);
        std_runtime_error::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_67: libcc2rs::LazyStatic<std___cpp2rust_generic_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_67,
                )))
            });
            __static
        }
    });
static mut category_68: libcc2rs::LazyStatic<std___cpp2rust_system_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_68,
                )))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {
    __empty: u8,
}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_thread_main,
    ) {
        let this = (this.as_ptr() as *const std_default_delete_std___cpp2rust_thread_main_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std___cpp2rust_thread_main>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_thread_main);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    pub pointer_: *mut std___cpp2rust_thread_main,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std___cpp2rust_thread_main , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_thread_main , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ ); let mut deleter : std_default_delete_std___cpp2rust_thread_main_ = <std_default_delete_std___cpp2rust_thread_main_ >::default() ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_thread_main) {
        std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ );
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ );
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_thread_main {
        let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ );
        let mut p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ );
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn __cpp2rust_check_thread_69(mut error: i32) {
    if ((error) != (0)) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind(
                        ((generic_category_63()).as_ptr() as *const std_error_category),
                    ),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                }),
                ("St9exception", |__p| {
                    Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                }),
            ],
        );
    }
}
pub unsafe fn __cpp2rust_system_time_70(
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> ::libc::timespec {
    let time = (time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    let left: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_44: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_43: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_43 = ({
                    let _a: *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = time ;
                    temporary!(__tmp_44 = std_chrono_steady_clock::now());
                    operator_sub_11(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_44))
                })
            );
            duration_cast_3(LvalueRef::bind(&mut __tmp_43))
        })
    };
    let mut ns: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_46: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_45: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_45 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_46 = std_chrono_system_clock::now ( ) ) ) ) ) , ) );
            duration_cast_3(LvalueRef::bind(&mut __tmp_45))
        })
    };
    if {
        temporary!(__tmp_47: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::is_gt(
            ({
                let _a: *const std_chrono_duration_long__std_ratio_1__1000000000__ = &left;
                temporary!(__tmp_47 = std_chrono_duration_long__std_ratio_1__1000000000__::zero());
                operator_cmp_6(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_47))
            }),
        )
    } {
        std_chrono_duration_long__std_ratio_1__1000000000__::operator_add_assign(
            LvalueRef::bind(&raw mut ns),
            LvalueRef::bind(&left),
        );
    }
    let mut result: ::libc::timespec = std::mem::zeroed();
    result.tv_sec = (((std_chrono_duration_long__std_ratio_1__1000000000__::count(
        LvalueRef::bind(&raw const ns),
    )) / (1000000000_i64)) as ::libc::time_t);
    result.tv_nsec = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
        LvalueRef::bind(&raw const ns),
    )) % (1000000000_i64));
    return result;
}pub unsafe fn __cpp2rust_deadline_71 ( time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let time = (time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    return {
        temporary!(__tmp_48: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_49: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_48 = std_chrono_steady_clock::now());
            temporary!(__tmp_49 = ceil_9(LvalueRef::bind(time),));
            operator_add_10(
                LvalueRef::bind(&mut __tmp_48),
                LvalueRef::bind(&mut __tmp_49),
            )
        })
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_defer_lock_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_try_to_lock_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_adopt_lock_t {
    __empty: u8,
}
pub static mut defer_lock_72: libcc2rs::LazyStatic<std_defer_lock_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_defer_lock_t>::default() });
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
        let this = (this.as_ptr() as *mut std_mutex);
        __cpp2rust_check_thread_69(libc::pthread_mutex_lock(
            (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t),
        ));
    }
    pub unsafe fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut std_mutex);
        return ((libc::pthread_mutex_trylock(
            (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t),
        )) == (0));
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_mutex);
        libc::pthread_mutex_unlock((&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t));
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_mutex_t {
        let this = (this.as_ptr() as *mut std_mutex);
        return (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
}
impl Destructible for std_mutex {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_mutex);
        libc::pthread_mutex_destroy((&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_lock_guard_std_mutex_ {
    mutex_: *mut std_mutex,
}
impl std_lock_guard_std_mutex_ {
    pub unsafe fn constructor_1(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = (mutex.as_ptr() as *mut std_mutex);
        (&raw mut (*this).mutex_).write(mutex);
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_lock_guard_std_mutex_);
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_lock_std_mutex_ {
    mutex_: *mut std_mutex,
    owns_: bool,
}
impl std_unique_lock_std_mutex_ {
    pub unsafe fn constructor_2(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = (mutex.as_ptr() as *mut std_mutex);
        (&raw mut (*this).mutex_).write((mutex));
        (&raw mut (*this).owns_).write(false);
        std_unique_lock_std_mutex_::lock(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mutex: LvalueRef<std_mutex>,
        mut _a1: std_defer_lock_t,
    ) {
        let mutex = (mutex.as_ptr() as *mut std_mutex);
        (&raw mut (*this).mutex_).write((mutex));
        (&raw mut (*this).owns_).write(false);
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_lock_std_mutex_);
        std_unique_lock_std_mutex_::check(LvalueRef::bind((this).cast_const()));
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = true;
    }
    pub unsafe fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut std_unique_lock_std_mutex_);
        std_unique_lock_std_mutex_::check(LvalueRef::bind((this).cast_const()));
        (*this).owns_ = std_mutex::try_lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        return (*this).owns_;
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_lock_std_mutex_);
        if !((*this).owns_) {
            __cpp2rust_check_thread_69(libc::EPERM);
        }
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = false;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std_mutex {
        let this = (this.as_ptr() as *mut std_unique_lock_std_mutex_);
        let mut mutex: *mut std_mutex = (*this).mutex_;
        (*this).mutex_ = std::ptr::null_mut();
        (*this).owns_ = false;
        return mutex;
    }
    pub unsafe fn owns_lock(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_lock_std_mutex_);
        return (*this).owns_;
    }
    pub unsafe fn mutex(this: LvalueRef<Const<Self>>) -> *mut std_mutex {
        let this = (this.as_ptr() as *const std_unique_lock_std_mutex_);
        return (*this).mutex_;
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_unique_lock_std_mutex_);
        if ((*this).mutex_).is_null() {
            __cpp2rust_check_thread_69(libc::EPERM);
        }
        if (*this).owns_ {
            __cpp2rust_check_thread_69(libc::EDEADLK);
        }
    }
}
impl Destructible for std_unique_lock_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_lock_std_mutex_);
        if (*this).owns_ {
            std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_lock_std_shared_mutex_ {
    mutex_: *mut std_shared_mutex,
    owns_: bool,
}
impl std_unique_lock_std_shared_mutex_ {
    pub unsafe fn constructor_2(this: *mut Self, mutex: LvalueRef<std_shared_mutex>) {
        let mutex = (mutex.as_ptr() as *mut std_shared_mutex);
        (&raw mut (*this).mutex_).write((mutex));
        (&raw mut (*this).owns_).write(false);
        std_unique_lock_std_shared_mutex_::lock(LvalueRef::bind(this));
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_lock_std_shared_mutex_);
        std_unique_lock_std_shared_mutex_::check(LvalueRef::bind((this).cast_const()));
        std_shared_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = true;
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_unique_lock_std_shared_mutex_);
        if ((*this).mutex_).is_null() {
            __cpp2rust_check_thread_69(libc::EPERM);
        }
        if (*this).owns_ {
            __cpp2rust_check_thread_69(libc::EDEADLK);
        }
    }
}
impl Destructible for std_unique_lock_std_shared_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_lock_std_shared_mutex_);
        if (*this).owns_ {
            std_shared_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_lock_std_unique_lock_std_mutex__ {
    mutex_: *mut std_unique_lock_std_mutex_,
    owns_: bool,
}
impl std_unique_lock_std_unique_lock_std_mutex__ {
    pub unsafe fn constructor_2(this: *mut Self, mutex: LvalueRef<std_unique_lock_std_mutex_>) {
        let mutex = (mutex.as_ptr() as *mut std_unique_lock_std_mutex_);
        (&raw mut (*this).mutex_).write((mutex));
        (&raw mut (*this).owns_).write(false);
        std_unique_lock_std_unique_lock_std_mutex__::lock(LvalueRef::bind(this));
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_lock_std_unique_lock_std_mutex__);
        std_unique_lock_std_unique_lock_std_mutex__::check(LvalueRef::bind((this).cast_const()));
        std_unique_lock_std_mutex_::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = true;
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_lock_std_unique_lock_std_mutex__);
        if !((*this).owns_) {
            __cpp2rust_check_thread_69(libc::EPERM);
        }
        std_unique_lock_std_mutex_::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = false;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std_unique_lock_std_mutex_ {
        let this = (this.as_ptr() as *mut std_unique_lock_std_unique_lock_std_mutex__);
        let mut mutex: *mut std_unique_lock_std_mutex_ = (*this).mutex_;
        (*this).mutex_ = std::ptr::null_mut();
        (*this).owns_ = false;
        return mutex;
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_unique_lock_std_unique_lock_std_mutex__);
        if ((*this).mutex_).is_null() {
            __cpp2rust_check_thread_69(libc::EPERM);
        }
        if (*this).owns_ {
            __cpp2rust_check_thread_69(libc::EDEADLK);
        }
    }
}
impl Destructible for std_unique_lock_std_unique_lock_std_mutex__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_lock_std_unique_lock_std_mutex__);
        if (*this).owns_ {
            std_unique_lock_std_mutex_::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_thread_main {
    pub __vptr: VPtr<std___cpp2rust_thread_main_VTable>,
}
pub struct std___cpp2rust_thread_main_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_thread_main, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_thread_main),
    pub __destroy: unsafe fn(*mut std___cpp2rust_thread_main),
    pub run: unsafe fn(LvalueRef<std___cpp2rust_thread_main>),
}
impl std___cpp2rust_thread_main {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_main>(c"St22__cpp2rust_thread_main"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this| pure_virtual_call(),
    };
    pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_thread_main))
            .__vptr
            .get()
            .run;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_thread_main {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_thread_main) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_main) {
        let __p = (__p as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_thread_main);
        let __p = (__p as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_main>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_thread_main);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__::run(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___cpp2rust_thread_main),
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
                    __base
                )
                    as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__),
            ))
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__),
                __base
            ) as *mut std___cpp2rust_thread_main),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
    ) -> *mut std___cpp2rust_thread_main {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main)
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>
    for std___cpp2rust_thread_main
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_thread_main,
    ) -> *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
            __base
        ) as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__)
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>,
    ) {
        let __p =
            (this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__);
        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__);
        __invoke_17(RvalueRef::bind(&mut (*this).f_));
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__::run(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___cpp2rust_thread_main),
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
                    __base
                )
                    as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__),
            ))
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__),
                __base
            ) as *mut std___cpp2rust_thread_main),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
    ) -> *mut std___cpp2rust_thread_main {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main)
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>
    for std___cpp2rust_thread_main
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_thread_main,
    ) -> *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
            __base
        ) as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__)
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>,
    ) {
        let __p =
            (this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__);
        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__);
        __invoke_19(RvalueRef::bind(&mut (*this).f_));
    }
}
impl
    std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__
{
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<W>, i32, LvalueRef<i32>)>>>,
        values_1: RvalueRef<*mut W>,
        values_2: RvalueRef<i32>,
        values_3: RvalueRef<*mut i32>,
    ) {
        let f = (f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<W>, i32, LvalueRef<i32>)>>);
        let values_1 = (values_1.as_ptr() as *mut *mut W);
        let values_2 = (values_2.as_ptr() as *mut i32);
        let values_3 = (values_3.as_ptr() as *mut *mut i32);
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__::__VTABLE_0));
        (&raw mut (*this).f_).write((*f));
        std_tuple_W_ptr__int__std_reference_wrapper_int__::constructor_3_1(
            &raw mut (*this).args_,
            RvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
            RvalueRef::bind(values_3),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__
{
    pub __base: std___cpp2rust_thread_main,
    f_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<W>, i32, LvalueRef<i32>)>>,
    args_: std_tuple_W_ptr__int__std_reference_wrapper_int__,
}
impl
    std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__
{
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>(c"St22__cpp2rust_thread_callIM1WFviRiEJPS0_iSt17reference_wrapperIiEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__, __base) as *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__, __base) as *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ );  ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__, __base) as *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, | unsafe { std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__::run(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_thread_main ), std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__, __base) as *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ )), ) },};
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ ), __base) as *mut std___cpp2rust_thread_main )), )
    }
}
impl Upcast<std___cpp2rust_thread_main> for std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ { unsafe fn upcast(__p: *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ ) -> *mut std___cpp2rust_thread_main  { (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ) } }
impl Downcast<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__> for std___cpp2rust_thread_main { unsafe fn downcast(__p: *mut std___cpp2rust_thread_main ) -> *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__  { (derived_ptr!(__p, std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__, __base) as *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ ) } }
impl Polymorphic for std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl
    std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__
{
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl
    std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__
{
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl
    std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__
{
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ );
        std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__::call_3_0_1_2 ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0__1__2_ >::default() , ) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ );
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_);
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ );
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_);
        std_tuple_W_ptr__int__std_reference_wrapper_int__::constructor_5(
            &raw mut (*this).args_,
            RvalueRef::bind(&mut (*_a0).args_),
        );
    }
    unsafe fn call_3_0_1_2(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0__1__2_) {
        let this = (this.as_ptr() as *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ );
        ({
            let _f: *mut MemberFunctionPointer<
                Option<unsafe fn(LvalueRef<W>, i32, LvalueRef<i32>)>,
            > = &mut (*this).f_;
            let _args_1: *mut *mut W =
                ((get_33(LvalueRef::bind(&mut (*this).args_))).as_ptr() as *mut *mut W);
            let _args_2: *mut i32 =
                ((get_34(LvalueRef::bind(&mut (*this).args_))).as_ptr() as *mut i32);
            let _args_3: *mut *mut i32 =
                ((get_35(LvalueRef::bind(&mut (*this).args_))).as_ptr() as *mut *mut i32);
            __invoke_20(
                RvalueRef::bind(_f),
                RvalueRef::bind(_args_1),
                RvalueRef::bind(_args_2),
                RvalueRef::bind(_args_3),
            )
        });
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__::run(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___cpp2rust_thread_main),
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
                    __base
                )
                    as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__),
            ))
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__),
                __base
            ) as *mut std___cpp2rust_thread_main),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
    ) -> *mut std___cpp2rust_thread_main {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main)
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>
    for std___cpp2rust_thread_main
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_thread_main,
    ) -> *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
            __base
        ) as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__)
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>,
    ) {
        let __p =
            (this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__);
        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__);
        __invoke_21(RvalueRef::bind(&mut (*this).f_));
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__::run(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___cpp2rust_thread_main),
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
                    __base
                )
                    as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__),
            ))
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__),
                __base
            ) as *mut std___cpp2rust_thread_main),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
    ) -> *mut std___cpp2rust_thread_main {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main)
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>
    for std___cpp2rust_thread_main
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_thread_main,
    ) -> *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
            __base
        ) as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__)
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>,
    ) {
        let __p =
            (this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__);
        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__);
        __invoke_23(RvalueRef::bind(&mut (*this).f_));
    }
}
pub unsafe fn __cpp2rust_run_thread_73(mut main: *mut ::libc::c_void) -> *mut ::libc::c_void {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(( main as *mut std___cpp2rust_thread_main ) ));
    std___cpp2rust_thread_main::run_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(&raw const owner ) , ) ) ) , ) ;
    return std::ptr::null_mut();
}
impl std_thread {
    pub unsafe fn constructor_2_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1((base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main ) ));
        __cpp2rust_check_thread_69 ( libcc2rs::c_pthread_create_unsafe((( & mut ( * this ) . id_ . thread_ as *mut u64 ) ), (std::ptr::null() ), (Some(__cpp2rust_run_thread_73 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void ) ), (( std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void ) )) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1((base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main ) ));
        __cpp2rust_check_thread_69 ( libcc2rs::c_pthread_create_unsafe((( & mut ( * this ) . id_ . thread_ as *mut u64 ) ), (std::ptr::null() ), (Some(__cpp2rust_run_thread_73 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void ) ), (( std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void ) )) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<W>, i32, LvalueRef<i32>)>>>,
        args_1: RvalueRef<*mut W>,
        args_2: RvalueRef<i32>,
        args_3: RvalueRef<*mut i32>,
    ) {
        let f = (f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<W>, i32, LvalueRef<i32>)>>);
        let args_1 = (args_1.as_ptr() as *mut *mut W);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut *mut i32);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1((base_ptr!({ let __p: *mut std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__  = Box::leak(Box::new(<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ >::zero_init())); std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__::constructor_1_1(__p, RvalueRef::bind(f ), RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 ), RvalueRef::bind(args_3 )) ;
__p } , __base) as *mut std___cpp2rust_thread_main ) ));
        __cpp2rust_check_thread_69 ( libcc2rs::c_pthread_create_unsafe((( & mut ( * this ) . id_ . thread_ as *mut u64 ) ), (std::ptr::null() ), (Some(__cpp2rust_run_thread_73 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void ) ), (( std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void ) )) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_4(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1((base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main ) ));
        __cpp2rust_check_thread_69 ( libcc2rs::c_pthread_create_unsafe((( & mut ( * this ) . id_ . thread_ as *mut u64 ) ), (std::ptr::null() ), (Some(__cpp2rust_run_thread_73 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void ) ), (( std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void ) )) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_5(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1((base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main ) ));
        __cpp2rust_check_thread_69 ( libcc2rs::c_pthread_create_unsafe((( & mut ( * this ) . id_ . thread_ as *mut u64 ) ), (std::ptr::null() ), (Some(__cpp2rust_run_thread_73 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void ) ), (( std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void ) )) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
pub unsafe fn operator_eq_74(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return ((a.thread_) == (b.thread_));
}
pub unsafe fn operator_cmp_75(
    mut a: std_thread_id,
    mut b: std_thread_id,
) -> libcc2rs::StrongOrdering {
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.thread_), &(b.thread_)));
}
pub unsafe fn operator_shl_76(
    os: LvalueRef<Stream>,
    mut value: std_thread_id,
) -> LvalueRef<Stream> {
    let os = (os.as_ptr() as *mut Stream);
    if ((value.thread_) == (0_u64)) {
        return LvalueRef::bind(
            &mut (*{
                (*os).put_str(
                    ::std::ffi::CStr::from_ptr(
                        (c"thread::id of a non-executing thread".as_ptr()) as *const libc::c_char,
                    )
                    .to_bytes(),
                );
                &mut (*os)
            }),
        );
    }
    return LvalueRef::bind(
        &mut (*{
            (*os).put((value.thread_));
            &mut (*os)
        }),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_thread_id {
    thread_: u64,
}
impl std_thread_id {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut thread: u64) {
        (&raw mut (*this).thread_).write(thread);
    }
}
impl Default for std_thread_id {
    fn default() -> Self {
        unsafe { std_thread_id { thread_: 0_u64 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_thread {
    id_: std_thread_id,
}
impl std_thread {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_thread>) {
        let other = (other.as_ptr() as *mut std_thread);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = (this.as_ptr() as *mut std_thread);
        let other = (other.as_ptr() as *mut std_thread);
        swap(
            (&mut (*this).id_).bind_lvalue(),
            (&mut (*other).id_).bind_lvalue(),
        );
    }
    pub unsafe fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_thread);
        return !({
            let _a: std_thread_id = (*this).id_;
            operator_eq_74(_a, <std_thread_id>::default())
        });
    }
    pub unsafe fn join(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_thread);
        __cpp2rust_check_thread_69(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_join(((*this).id_.thread_), (std::ptr::null_mut()))
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn detach(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_thread);
        __cpp2rust_check_thread_69(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_detach(((*this).id_.thread_))
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = (this.as_ptr() as *const std_thread);
        return (*this).id_;
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = (this.as_ptr() as *mut std_thread);
        return (*this).id_.thread_;
    }
    pub unsafe fn hardware_concurrency() -> u32 {
        return ((libc::sysconf(((84_u32) as i32))) as u32);
    }
}
impl Destructible for std_thread {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_thread);
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_thread>,
    ) -> LvalueRef<std_thread> {
        let this = (this.as_ptr() as *mut std_thread);
        let other = (other.as_ptr() as *mut std_thread);
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_thread {
    fn default() -> Self {
        unsafe {
            std_thread {
                id_: <std_thread_id>::default(),
            }
        }
    }
}
pub unsafe fn get_id_77() -> std_thread_id {
    return {
        let mut __v: std_thread_id = ZeroInitialization::zero_init();
        std_thread_id::constructor_2(&raw mut __v, libc::pthread_self());
        __v
    };
}
pub type std_cv_status = i32;
pub const std_cv_status_no_timeout: std_cv_status = 0;
pub const std_cv_status_timeout: std_cv_status = 1;
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_condition_variable {
    cond_: ::libc::pthread_cond_t,
}
impl std_condition_variable {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).cond_).write(std::mem::zeroed());
    }
    pub unsafe fn notify_one(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_condition_variable);
        libc::pthread_cond_signal((&mut (*this).cond_ as *mut ::libc::pthread_cond_t));
    }
    pub unsafe fn notify_all(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_condition_variable);
        libc::pthread_cond_broadcast((&mut (*this).cond_ as *mut ::libc::pthread_cond_t));
    }
    pub unsafe fn wait(this: LvalueRef<Self>, lock: LvalueRef<std_unique_lock_std_mutex_>) {
        let this = (this.as_ptr() as *mut std_condition_variable);
        let lock = (lock.as_ptr() as *mut std_unique_lock_std_mutex_);
        libc::pthread_cond_wait(
            (&mut (*this).cond_ as *mut ::libc::pthread_cond_t),
            (std_mutex::native_handle(LvalueRef::bind(
                &raw mut (*std_unique_lock_std_mutex_::mutex(LvalueRef::bind(&raw const (*lock)))),
            ))),
        );
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_cond_t {
        let this = (this.as_ptr() as *mut std_condition_variable);
        return (&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
    pub unsafe fn wait_8_class__lambda_at_std_thread_cpp_32_18_(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        mut predicate: FnPtr<fn() -> bool>,
    ) {
        let this = (this.as_ptr() as *mut std_condition_variable);
        let lock = (lock.as_ptr() as *mut std_unique_lock_std_mutex_);
        'loop_: while !(predicate.call()) {
            std_condition_variable::wait(LvalueRef::bind(this), LvalueRef::bind(lock));
        }
    }
    pub unsafe fn wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_cv_status {
        let this = (this.as_ptr() as *mut std_condition_variable);
        let lock = (lock.as_ptr() as *mut std_unique_lock_std_mutex_);
        let time = (time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
        let mut end: ::libc::timespec = __cpp2rust_system_time_70(LvalueRef::bind(time));
        libc::pthread_cond_timedwait(
            (&mut (*this).cond_ as *mut ::libc::pthread_cond_t),
            (std_mutex::native_handle(LvalueRef::bind(
                &raw mut (*std_unique_lock_std_mutex_::mutex(LvalueRef::bind(&raw const (*lock)))),
            ))),
            ((&mut end as *mut ::libc::timespec).cast_const()),
        );
        return if {
            temporary!(__tmp_50: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            libcc2rs::is_lt(
                ({
                    temporary!(__tmp_50 = std_chrono_steady_clock::now());
                    operator_cmp_12(LvalueRef::bind(&mut __tmp_50), LvalueRef::bind(time))
                }),
            )
        } {
            std_cv_status_no_timeout
        } else {
            std_cv_status_timeout
        };
    }
    pub unsafe fn wait_until_10_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000____class__lambda_at_std_thread_cpp_144_28_(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
        mut predicate: FnPtr<fn() -> bool>,
    ) -> bool {
        let this = (this.as_ptr() as *mut std_condition_variable);
        let lock = (lock.as_ptr() as *mut std_unique_lock_std_mutex_);
        let time = (time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
        'loop_: while !(predicate.call()) {
            if ( ( std_condition_variable::wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(this ) , LvalueRef ::bind ( lock ) , LvalueRef ::bind ( time ) , ) ) == ( std_cv_status_timeout ) ) { return predicate .call ( ) ;
}
        }
        return true;
    }
    pub unsafe fn wait_for_11_long_struct_std_ratio_1__1000_(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) -> std_cv_status {
        let this = (this.as_ptr() as *mut std_condition_variable);
        let lock = (lock.as_ptr() as *mut std_unique_lock_std_mutex_);
        let time = (time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
        return {
            temporary!(__tmp_51: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_51 = __cpp2rust_deadline_71(LvalueRef::bind(time),));
                std_condition_variable::wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(this ) , LvalueRef ::bind ( lock ) , LvalueRef ::bind ( & mut __tmp_51 ) , )
            })
        };
    }
    pub unsafe fn wait_for_12_long_struct_std_ratio_1__1000__class__lambda_at_std_thread_cpp_144_28_(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
        mut predicate: FnPtr<fn() -> bool>,
    ) -> bool {
        let this = (this.as_ptr() as *mut std_condition_variable);
        let lock = (lock.as_ptr() as *mut std_unique_lock_std_mutex_);
        let time = (time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
        return {
            temporary!(__tmp_52: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_52 = __cpp2rust_deadline_71(LvalueRef::bind(time),));
                std_condition_variable::wait_until_10_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000____class__lambda_at_std_thread_cpp_144_28_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( lock ) , LvalueRef ::bind ( & mut __tmp_52 ) , predicate .move_from() , )
            })
        };
    }
}
impl Destructible for std_condition_variable {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_condition_variable);
        libc::pthread_cond_destroy((&mut (*this).cond_ as *mut ::libc::pthread_cond_t));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    pub __allocator_: *mut CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_48 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = (args.as_ptr() as *const (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = (args.as_ptr() as *mut (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__)
    }
}
pub unsafe fn __cpp2rust_tree_next_78(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).right)) {
        link = parent;
        parent = (*parent).parent;
    }
    return if (((*link).right) != (parent)) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_79(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).left)) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_80(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if ((parent) == (header)) {
        (*header).parent = to;
    } else if ((from) == ((*parent).left)) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_81(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_80(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_82(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_80(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_83(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if ((parent) == (header)) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if ((parent) == ((*header).left)) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if ((parent) == ((*header).right)) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = ((parent) == ((*grandparent).left));
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if ((link) == ((*parent).right)) {
                __cpp2rust_tree_rotate_left_81(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_82(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_82(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_81(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, i32) {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
            .value as *mut (i32, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (*this).__link_ = __cpp2rust_tree_next_78((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_78((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_84(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_49 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); __cpp2rust_delete_48 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_51 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_53: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_53 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_84 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_53 ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_54: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_54 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_79 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_83 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); { return { temporary!(__tmp_55: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_55, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_55 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); return __cpp2rust_new_node_40 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *const (i32, i32) ); return __cpp2rust_new_node_42 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *mut (i32, i32) ); return __cpp2rust_new_node_43 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_58 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_53 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_55 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__int__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_> for std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { unsafe fn upcast(__p: *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ) } }
impl Downcast<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ) -> *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___  { (derived_ptr!(__p, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___, __base) as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) } }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_56: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_56, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_56 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_57: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_57 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_57 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_recursive_mutex {
    mutex_: ::libc::pthread_mutex_t,
}
impl std_recursive_mutex {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mutex_).write(std::mem::zeroed());
        let mut attr: ::libc::pthread_mutexattr_t = std::mem::zeroed();
        libc::pthread_mutexattr_init((&mut attr as *mut ::libc::pthread_mutexattr_t));
        libc::pthread_mutexattr_settype(
            (&mut attr as *mut ::libc::pthread_mutexattr_t),
            ((1_u32) as i32),
        );
        libc::pthread_mutex_init(
            (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t),
            ((&mut attr as *mut ::libc::pthread_mutexattr_t).cast_const()),
        );
        libc::pthread_mutexattr_destroy((&mut attr as *mut ::libc::pthread_mutexattr_t));
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_recursive_mutex);
        __cpp2rust_check_thread_69(libc::pthread_mutex_lock(
            (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t),
        ));
    }
    pub unsafe fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut std_recursive_mutex);
        return ((libc::pthread_mutex_trylock(
            (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t),
        )) == (0));
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_recursive_mutex);
        libc::pthread_mutex_unlock((&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t));
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_mutex_t {
        let this = (this.as_ptr() as *mut std_recursive_mutex);
        return (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
}
impl Destructible for std_recursive_mutex {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_recursive_mutex);
        libc::pthread_mutex_destroy((&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std___cpp2rust_timed_mutex_std_mutex_ {
    pub __base: std_mutex,
}
impl Upcast<std_mutex> for std___cpp2rust_timed_mutex_std_mutex_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_timed_mutex_std_mutex_) -> *mut std_mutex {
        (base_ptr!(__p, __base) as *mut std_mutex)
    }
}
impl Downcast<std___cpp2rust_timed_mutex_std_mutex_> for std_mutex {
    unsafe fn downcast(__p: *mut std_mutex) -> *mut std___cpp2rust_timed_mutex_std_mutex_ {
        (derived_ptr!(__p, std___cpp2rust_timed_mutex_std_mutex_, __base)
            as *mut std___cpp2rust_timed_mutex_std_mutex_)
    }
}
impl std___cpp2rust_timed_mutex_std_mutex_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_mutex::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn try_lock_for_1_long_struct_std_ratio_1__1000_(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) -> bool {
        let this = (this.as_ptr() as *mut std___cpp2rust_timed_mutex_std_mutex_);
        let time = (time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
        return {
            temporary!(__tmp_58: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_58 = __cpp2rust_deadline_71(LvalueRef::bind(time),));
                std___cpp2rust_timed_mutex_std_mutex_::try_lock_until_2_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut __tmp_58 ) , )
            })
        };
    }
    pub unsafe fn try_lock_until_2_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> bool {
        let this = (this.as_ptr() as *mut std___cpp2rust_timed_mutex_std_mutex_);
        let time = (time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
        let mut __do_while = true;
        'loop_: while __do_while
            || ({
                temporary!(__tmp_59: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
                libcc2rs::is_lt(
                    ({
                        temporary!(__tmp_59 = std_chrono_steady_clock::now());
                        operator_cmp_12(LvalueRef::bind(&mut __tmp_59), LvalueRef::bind(time))
                    }),
                )
            })
        {
            __do_while = false;
            let mut end: ::libc::timespec = __cpp2rust_system_time_70(LvalueRef::bind(time));
            if ((libc::pthread_mutex_timedlock(
                (std_mutex::native_handle(LvalueRef::bind(&raw mut (*this).__base))),
                ((&mut end as *mut ::libc::timespec).cast_const()),
            )) == (0))
            {
                return true;
            }
        }
        return false;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_timed_mutex {
    pub __base: std___cpp2rust_timed_mutex_std_mutex_,
}
impl Upcast<std___cpp2rust_timed_mutex_std_mutex_> for std_timed_mutex {
    unsafe fn upcast(__p: *mut std_timed_mutex) -> *mut std___cpp2rust_timed_mutex_std_mutex_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_timed_mutex_std_mutex_)
    }
}
impl Downcast<std_timed_mutex> for std___cpp2rust_timed_mutex_std_mutex_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_timed_mutex_std_mutex_) -> *mut std_timed_mutex {
        (derived_ptr!(__p, std_timed_mutex, __base) as *mut std_timed_mutex)
    }
}
impl Upcast<std_mutex> for std_timed_mutex {
    unsafe fn upcast(__p: *mut std_timed_mutex) -> *mut std_mutex {
        (base_ptr!(__p, __base.__base) as *mut std_mutex)
    }
}
impl Downcast<std_timed_mutex> for std_mutex {
    unsafe fn downcast(__p: *mut std_mutex) -> *mut std_timed_mutex {
        (derived_ptr!(__p, std_timed_mutex, __base.__base) as *mut std_timed_mutex)
    }
}
impl std_timed_mutex {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_timed_mutex_std_mutex_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
pub unsafe fn __cpp2rust_try_lock_85(lock: LvalueRef<std_mutex>) -> i32 {
    let lock = (lock.as_ptr() as *mut std_mutex);
    return if std_mutex::try_lock(LvalueRef::bind(&raw mut (*lock))) {
        -1_i32
    } else {
        0
    };
}
pub unsafe fn __cpp2rust_try_lock_86(lock: LvalueRef<std_unique_lock_std_mutex_>) -> i32 {
    let lock = (lock.as_ptr() as *mut std_unique_lock_std_mutex_);
    return if std_unique_lock_std_mutex_::try_lock(LvalueRef::bind(&raw mut (*lock))) {
        -1_i32
    } else {
        0
    };
}
pub unsafe fn lock_87(
    l1: LvalueRef<std_unique_lock_std_mutex_>,
    l2: LvalueRef<std_unique_lock_std_mutex_>,
) {
    let l1 = (l1.as_ptr() as *mut std_unique_lock_std_mutex_);
    let l2 = (l2.as_ptr() as *mut std_unique_lock_std_mutex_);
    'loop_: while true {
        object!(
            first,
            std_unique_lock_std_unique_lock_std_mutex__::constructor_2(LvalueRef::bind(l1))
        );
        if ((__cpp2rust_try_lock_86(LvalueRef::bind(l2))) == (-1_i32)) {
            std_unique_lock_std_unique_lock_std_mutex__::release(LvalueRef::bind(&raw mut first));
            return;
        }
        std_unique_lock_std_unique_lock_std_mutex__::unlock(LvalueRef::bind(&raw mut first));
        libc::sched_yield();
    }
}
pub unsafe fn lock_88(l1: LvalueRef<std_mutex>, l2: LvalueRef<std_mutex>) {
    let l1 = (l1.as_ptr() as *mut std_mutex);
    let l2 = (l2.as_ptr() as *mut std_mutex);
    'loop_: while true {
        object!(
            first,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(l1))
        );
        if ((__cpp2rust_try_lock_85(LvalueRef::bind(l2))) == (-1_i32)) {
            std_unique_lock_std_mutex_::release(LvalueRef::bind(&raw mut first));
            return;
        }
        std_unique_lock_std_mutex_::unlock(LvalueRef::bind(&raw mut first));
        libc::sched_yield();
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_scoped_lock_std_mutex__std_mutex_ {
    mutexes_: std_tuple_std_mutex_ref__std_mutex_ref_,
}
impl std_scoped_lock_std_mutex__std_mutex_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mutexes_0: LvalueRef<std_mutex>,
        mutexes_1: LvalueRef<std_mutex>,
    ) {
        let mutexes_0 = (mutexes_0.as_ptr() as *mut std_mutex);
        let mutexes_1 = (mutexes_1.as_ptr() as *mut std_mutex);
        std_tuple_std_mutex_ref__std_mutex_ref_::constructor_2_1(
            &raw mut (*this).mutexes_,
            LvalueRef::bind(mutexes_0),
            LvalueRef::bind(mutexes_1),
        );
        lock_88(LvalueRef::bind(mutexes_0), LvalueRef::bind(mutexes_1));
    }
}
impl Destructible for std_scoped_lock_std_mutex__std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_scoped_lock_std_mutex__std_mutex_);
        {
            temporary!(__tmp_60: FnPtr<fn(LvalueRef<std_mutex >,LvalueRef<std_mutex >,)> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_60 = FnPtr::<fn(LvalueRef<std_mutex>, LvalueRef<std_mutex>)>::new(
                        |mutexes_0: LvalueRef<std_mutex>, mutexes_1: LvalueRef<std_mutex>| {
                            unsafe {
                                let mutexes_0 = (mutexes_0.as_ptr() as *mut std_mutex);
                                let mutexes_1 = (mutexes_1.as_ptr() as *mut std_mutex);
                                {
                                    std_mutex::unlock(LvalueRef::bind(&raw mut (*mutexes_0)));
                                    std_mutex::unlock(LvalueRef::bind(&raw mut (*mutexes_1)))
                                };
                            }
                        }
                    )
                );
                apply_39(
                    RvalueRef::bind(&mut __tmp_60),
                    LvalueRef::bind(&mut (*this).mutexes_),
                )
            })
        };
    }
}
pub unsafe fn call_once_89(flag: LvalueRef<std_once_flag>, f: RvalueRef<FnPtr<fn()>>) {
    let flag = (flag.as_ptr() as *mut std_once_flag);
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    if std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
        LvalueRef::bind(&raw const (*flag).done_.__base),
        (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_60)),
    ) {
        return;
    }
    object!(
        lock,
        std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*flag).mutex_))
    );
    if !(std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
        LvalueRef::bind(&raw const (*flag).done_.__base),
        (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_60)),
    )) {
        __invoke_18(RvalueRef::bind(f));
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::store(
            LvalueRef::bind(&raw mut (*flag).done_.__base),
            true,
            (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_60)),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_once_flag {
    mutex_: std_mutex,
    done_: std_atomic_bool_,
}
impl std_once_flag {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
            }
        });
        std_atomic_bool_::constructor_2(&raw mut (*this).done_, false);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2(this: *mut Self, mut slots: *mut *mut Vec<libc::c_char> , mut mask: usize , mut position: usize , ) { (&raw mut (*this).__slots_).write(slots ); (&raw mut (*this).__mask_).write(mask ); (&raw mut (*this).__position_).write(position ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); return LvalueRef ::bind ( & mut ( * ( * ( * this ) . __slots_ . offset ( ( ( ( ( * this ) . __position_ ) & ( ( * this ) . __mask_ ) ) ) as isize ) ) ) ) ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); ( * this ) . __position_ .prefix_inc() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_2(this: *mut Self, mut slots: *mut *mut Vec<libc::c_char> , mut mask: usize , mut position: usize , ) { (&raw mut (*this).__slots_).write(slots ); (&raw mut (*this).__mask_).write(mask ); (&raw mut (*this).__position_).write(position ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); return LvalueRef ::bind ( & ( * ( * ( * this ) . __slots_ . offset ( ( ( ( ( * this ) . __position_ ) & ( ( * this ) . __mask_ ) ) ) as isize ) ) ) ) ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); ( * this ) . __position_ .prefix_inc() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_eq_90(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    return (((*a).__position_) == ((*b).__position_));
}
pub unsafe fn operator_eq_91(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    return (((*a).__position_) == ((*b).__position_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    slots_: *mut *mut Vec<libc::c_char>,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); } pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = (other.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); __cpp2rust_copied_50 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( { let _first: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_9(this: *mut Self, other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).slots_).write(( * other ) . slots_ ); (&raw mut (*this).capacity_).write(( * other ) . capacity_ ); (&raw mut (*this).first_).write(( * other ) . first_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . slots_ = std::ptr::null_mut() ;
( * other ) . capacity_ = 0_usize ;
( * other ) . first_ = 0_usize ;
( * other ) . size_ = 0_usize ;
} pub unsafe fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , 0_usize , ) ;
} pub unsafe fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
} pub unsafe fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( { let _index: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , _index , ) } ) ;
} pub unsafe fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( { let _index: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , _index , ) } ) ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( ( ( * this ) . size_ ) == ( 0_usize ) ) ;
} pub unsafe fn operator_index_37 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ) ) ;
} pub unsafe fn front_41 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * ((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , 0_usize , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
} pub unsafe fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let value = (value.as_ptr() as *const Vec<libc::c_char> ); ( { let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn push_back_46 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let value = (value.as_ptr() as *mut Vec<libc::c_char> ); ( { let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn pop_back ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( * this ) . size_ .prefix_dec() ;
( { let _value: *mut Vec<libc::c_char>  = ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn pop_front ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( { let _value: *mut Vec<libc::c_char>  = ( * ( * this ) . slots_ . offset ( ( ( ( ( * this ) . first_ ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) , _value , ) } ) ;
( * this ) . first_ .prefix_inc() ;
( * this ) . size_ .prefix_dec() ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ( ( ( * this ) . size_ ) > ( 0_usize ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this ) , ) ;
} } unsafe fn __delete ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); __cpp2rust_delete_47 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , value , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); swap((& mut ( * this ) . slots_ ).bind_lvalue(), (& mut ( * other ) . slots_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . capacity_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . capacity_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . first_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . first_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_52 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_61: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = & position ; temporary!(__tmp_61 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_91 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_61 ) , ) } ) ) } { 'for_body: { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ;
} std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_7 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __reserve_one ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( * this ) . size_ ) < ( ( * this ) . capacity_ ) ) { ;
return ;
;
} let mut capacity : usize = if ( ( ( * this ) . capacity_ ) == ( 0_usize ) ) { 8_usize } else { ( ( * this ) . capacity_ ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : *mut *mut Vec<libc::c_char> = Box::leak((0..capacity ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut Vec<libc::c_char> ]>>()) .as_mut_ptr() ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( ( * this ) . size_ ) ) { 'for_body: { ( * slots . offset ( ( i ) as isize ) ) = ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ;
} i .prefix_inc() ;
} } { let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
( * this ) . slots_ = slots ;
( * this ) . capacity_ = capacity ;
( * this ) . first_ = 0_usize ;
} unsafe fn __link_back ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reserve_one ( LvalueRef::bind(this ) , ) ;
( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) = value ;
( * this ) . size_ .prefix_inc() ;
} pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut assigned : usize = 0_usize ;
;
;
'loop_: while ( ( ( assigned ) < ( ( * this ) . size_ ) ) ) && ( ! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_90 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) ) { match ((((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , assigned , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char> ), (((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> )  as *const Vec<libc::c_char> ),) { (__tmp_62, __tmp_63,) => { {( * __tmp_62 ) = ((( * __tmp_63 ) ).clone()) ;
} } } ;
assigned .prefix_inc() ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} 'loop_: while ( ( ( * this ) . size_ ) > ( assigned ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_back ( LvalueRef::bind(this ) , ) ;
} std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , first , last , ) ;
} unsafe fn __new_63_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<libc::c_char> >, ) -> *mut Vec<libc::c_char> { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_element_45 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_63_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut Vec<libc::c_char> { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); return __cpp2rust_new_element_46 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_90 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) , ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_replaces_allocator_57 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
} ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_59 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
( { let _first: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( this ) != ( ( other ) ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_54 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_56 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { c : std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1(this: *mut Self, ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1(&raw mut (*this).c) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
 } }); } pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::empty ( LvalueRef::bind(&raw const ( * this ) . c ) , ) ;
} pub unsafe fn front_11 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); return LvalueRef ::bind ( ((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_41 ( LvalueRef::bind(&raw mut ( * this ) . c ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ;
} pub unsafe fn push_16 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let value = (value.as_ptr() as *mut Vec<libc::c_char> ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(&raw mut ( * this ) . c ) , RvalueRef ::bind ( value ) , ) ;
} pub unsafe fn pop ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(&raw mut ( * this ) . c ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, _a0: LvalueRef<Const<std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(&raw mut (*this).c, LvalueRef::bind(& ( * _a0 ) . c )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
 } }); } pub unsafe fn constructor_11(this: *mut Self, _a0: RvalueRef<std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(&raw mut (*this).c, RvalueRef::bind(& mut ( * _a0 ) . c )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
 } }); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_shared_mutex {
    lock_: ::libc::pthread_rwlock_t,
}
impl std_shared_mutex {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).lock_).write(std::mem::zeroed());
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        __cpp2rust_check_thread_69(libc::pthread_rwlock_wrlock(
            (&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t),
        ));
    }
    pub unsafe fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        return ((libc::pthread_rwlock_trywrlock(
            (&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t),
        )) == (0));
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        libc::pthread_rwlock_unlock((&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t));
    }
    pub unsafe fn lock_shared(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        __cpp2rust_check_thread_69(libc::pthread_rwlock_rdlock(
            (&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t),
        ));
    }
    pub unsafe fn try_lock_shared(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        return ((libc::pthread_rwlock_tryrdlock(
            (&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t),
        )) == (0));
    }
    pub unsafe fn unlock_shared(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        libc::pthread_rwlock_unlock((&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t));
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_rwlock_t {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        return (&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t);
    }
}
impl Destructible for std_shared_mutex {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        libc::pthread_rwlock_destroy((&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_shared_lock_std_shared_mutex_ {
    mutex_: *mut std_shared_mutex,
    owns_: bool,
}
impl std_shared_lock_std_shared_mutex_ {
    pub unsafe fn constructor_2(this: *mut Self, mutex: LvalueRef<std_shared_mutex>) {
        let mutex = (mutex.as_ptr() as *mut std_shared_mutex);
        (&raw mut (*this).mutex_).write((mutex));
        (&raw mut (*this).owns_).write(false);
        std_shared_lock_std_shared_mutex_::lock(LvalueRef::bind(this));
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_lock_std_shared_mutex_);
        std_shared_lock_std_shared_mutex_::check(LvalueRef::bind((this).cast_const()));
        std_shared_mutex::lock_shared(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = true;
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_shared_lock_std_shared_mutex_);
        if ((*this).mutex_).is_null() {
            __cpp2rust_check_thread_69(libc::EPERM);
        }
        if (*this).owns_ {
            __cpp2rust_check_thread_69(libc::EDEADLK);
        }
    }
}
impl Destructible for std_shared_lock_std_shared_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_shared_lock_std_shared_mutex_);
        if (*this).owns_ {
            std_shared_mutex::unlock_shared(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        }
    }
}
pub unsafe fn sleep_for_92(time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>) {
    let time = (time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__);
    if {
        temporary!(__tmp_64: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        libcc2rs::is_lteq(
            ({
                let _a: *const std_chrono_duration_long__std_ratio_1__1000__ = time;
                temporary!(__tmp_64 = std_chrono_duration_long__std_ratio_1__1000__::zero());
                operator_cmp_7(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_64))
            }),
        )
    } {
        return;
    }
    let ns: std_chrono_duration_long__std_ratio_1__1000000000__ =
        duration_cast_1(LvalueRef::bind(time));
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
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___ { q : std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , m : std_mutex , c : std_condition_variable , closed : bool , }
impl Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn push(this: LvalueRef<Self>, t: ParameterObject<Vec<libc::c_char>>) {
        let t = (t.as_ptr() as *mut Vec<libc::c_char>);
        let this = (this.as_ptr()
            as *mut Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        {
            object!(
                lock,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).m))
            );
            std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::push_16 ( LvalueRef::bind(&raw mut ( * this ) . q ) , RvalueRef ::bind ( t ) , ) ;
        }
        std_condition_variable::notify_one(LvalueRef::bind(&raw mut (*this).c));
    }
    pub unsafe fn pop(this: LvalueRef<Self>, t: LvalueRef<Vec<libc::c_char>>) -> bool {
        let this = (this.as_ptr()
            as *mut Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        let t = (t.as_ptr() as *mut Vec<libc::c_char>);
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).m))
        );
        ({
            let _predicate: FnPtr<fn() -> bool> = lambda!(
                {
                    let this_ : *mut Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___ = this ;
                },
                || -> bool {
                    return ( ( * this_ ) . closed ) || ( ! ( std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::empty ( LvalueRef::bind(&raw const ( * this_ ) . q ) , ) ) ) ;
                }
            );
            std_condition_variable::wait_8_class__lambda_at_std_thread_cpp_32_18_(
                LvalueRef::bind(&raw mut (*this).c),
                LvalueRef::bind(&mut lock),
                _predicate,
            )
        });
        if std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::empty ( LvalueRef::bind(&raw const ( * this ) . q ) , ) { return false ;
}
        {
            ( * t ) = std::mem::replace((&mut ( * ((std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::front_11 ( LvalueRef::bind(&raw mut ( * this ) . q ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ), vec![0]) ;
        };
        std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::pop ( LvalueRef::bind(&raw mut ( * this ) . q ) , ) ;
        return true;
    }
    pub unsafe fn close(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        object!(
            l,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).m))
        );
        (*this).closed = true;
        std_condition_variable::notify_all(LvalueRef::bind(&raw mut (*this).c));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1(&raw mut (*this).q) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).q));
            }
        });
        std_mutex::constructor_1(&raw mut (*this).m);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).m));
            }
        });
        std_condition_variable::constructor_1(&raw mut (*this).c);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
        (&raw mut (*this).closed).write(false);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Logger {
    pub name: Vec<libc::c_char>,
}
impl Logger {
    pub unsafe fn constructor_1(this: *mut Self, n: ParameterObject<Vec<libc::c_char>>) {
        let n = (n.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).name).write(std::mem::replace((&mut (*n)), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
            }
        });
    }
}
impl Destructible for Logger {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Logger);
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"bye ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*this).name)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
    }
}
pub static mut counter_93: libcc2rs::LazyThreadLocal<i32> =
    libcc2rs::LazyThreadLocal::new(|| unsafe { 10 });
pub unsafe fn log_94() -> LvalueRef<Logger> {
    l_95_guard.with(|__guard| {
        __guard.init_unsafe(|| unsafe {
            let __static: Logger = {
                temporary!(__tmp_65: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: Logger = ZeroInitialization::zero_init();
                    Logger::constructor_1(
                        &raw mut __v,
                        ParameterObject::bind(temporary!(
                            __tmp_65 = std::slice::from_raw_parts(
                                (c"tl".as_ptr()),
                                (0..).take_while(|&i| *(c"tl".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        )),
                    );
                    __v
                }
            };
            libcc2rs::put_static_value(__static);
            libcc2rs::LazyThreadLocal::get(&raw mut l_95);
        })
    });
    return LvalueRef::bind(&mut (*libcc2rs::LazyThreadLocal::get(&raw mut l_95)));
}
static mut l_95: libcc2rs::LazyThreadLocal<Logger> = libcc2rs::LazyThreadLocal::new(|| unsafe {
    {
        let __static: Logger = libcc2rs::take_static_value();
        libcc2rs::register_thread_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                libcc2rs::LazyThreadLocal::get(&raw mut l_95),
            ))
        });
        __static
    }
});
thread_local!(
    static l_95_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
);
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct Bank {
    pub m: std_shared_mutex,
    pub a: std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
}
impl Bank {
    pub unsafe fn add(this: LvalueRef<Self>, mut k: i32, mut v: i32) {
        let this = (this.as_ptr() as *mut Bank);
        object!(
            l,
            std_unique_lock_std_shared_mutex_::constructor_2(LvalueRef::bind(&mut (*this).m))
        );
        ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut ( * this ) . a ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) += v ;
    }
    pub unsafe fn get(this: LvalueRef<Self>, mut k: i32) -> i32 {
        let this = (this.as_ptr() as *mut Bank);
        object!(
            l,
            std_shared_lock_std_shared_mutex_::constructor_2(LvalueRef::bind(&mut (*this).m))
        );
        return ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut ( * this ) . a ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) ;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_shared_mutex::constructor_1(&raw mut (*this).m);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).m));
            }
        });
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1(
            &raw mut (*this).a,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct W {
    pub n: i32,
}
impl W {
    pub unsafe fn run(this: LvalueRef<Self>, mut k: i32, out: LvalueRef<i32>) {
        let this = (this.as_ptr() as *mut W);
        let out = (out.as_ptr() as *mut i32);
        (*out) = (((*this).n) * (k));
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const W);
    }
}
pub static mut once_96: libcc2rs::LazyStatic<std_once_flag> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std_once_flag = {
                let mut __v: std_once_flag = ZeroInitialization::zero_init();
                std_once_flag::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut once_96,
                )))
            });
            __static
        }
    });
pub static mut inits_97: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Single {
    pub v: i32,
}
impl Single {
    pub unsafe fn get() -> LvalueRef<Single> {
        s_98_guard.init_unsafe(|| unsafe {
            let __static: Single = {
                let mut __v: Single = ZeroInitialization::zero_init();
                Single::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::put_static_value(__static);
            libcc2rs::LazyStatic::get(&raw mut s_98);
        });
        return LvalueRef::bind(&mut (*libcc2rs::LazyStatic::get(&raw mut s_98)));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(0);
        {
            temporary!(__tmp_67: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_66: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_66,
                    std_chrono_duration_long__std_ratio_1__1000__::constructor_3_2(
                        &raw mut __tmp_66,
                        LvalueRef::bind(temporary!(__tmp_67 = 2))
                    )
                );
                sleep_for_92(LvalueRef::bind(&mut __tmp_66))
            })
        };
        (*libcc2rs::LazyStatic::get(&raw mut inits_97)).prefix_inc();
    }
}
static mut s_98: libcc2rs::LazyStatic<Single> =
    libcc2rs::LazyStatic::new(|| unsafe { libcc2rs::take_static_value() });
static s_98_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        q,
        Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1()
    );
    object!(got, (CxxVector<Vec<libc::c_char>>), |got| {
        Constructor::construct((got), ())
    });
    object!(t, (std_thread), |t| {
        temporary!(__tmp_68: FnPtr<fn()> = ZeroInitialization::zero_init());
        std_thread::constructor_2_1(
            t,
            RvalueRef::bind(temporary!(
                __tmp_68 = lambda!(
                    {
                        let q : *mut Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___ = & mut q ;
                        let got: *mut CxxVector<Vec<libc::c_char>> = &mut got;
                    },
                    || {
                        let mut s: Vec<libc::c_char> = vec![0];
                        let _dtor_s = DestroyGuard::new(&raw mut s);
                        'loop_: while Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___::pop ( LvalueRef::bind(&raw mut ( * q ) ) , LvalueRef ::bind ( & mut s ) , ) { CxxVector::push_back((got ).bind_lvalue(), (& mut s ).bind_lvalue_const()) ;
}
                    }
                )
            )),
        )
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                {
                    temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    temporary!(__tmp_69: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_69 = {
                                let mut __s = ::std::slice::from_raw_parts(
                                    (c"item".as_ptr()),
                                    libc::strlen((c"item".as_ptr())),
                                )
                                .to_vec();
                                __s.extend_from_slice(
                                    (&(*temporary!(
                                        __tmp_70 = (i)
                                            .format_into(&mut std::fmt::NumBuffer::new())
                                            .bytes()
                                            .map(|__b| __b as libc::c_char)
                                            .chain([0])
                                            .collect::<Vec<_>>()
                                    ))),
                                );
                                __s
                            }
                        );
                        Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___::push ( LvalueRef::bind(&raw mut q ) , ParameterObject::bind(& mut __tmp_69) , )
                    })
                };
            }
            i.postfix_inc();
        }
    }
    Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___::close(
        LvalueRef::bind(&raw mut q),
    );
    std_thread::join(LvalueRef::bind(&raw mut t));
    {
        let mut __begin1: RandomAccessIterator<Vec<libc::c_char>> = (got).begin();
        let mut __end1: RandomAccessIterator<Vec<libc::c_char>> = (got).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let s: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*s))));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    object!(b, Bank::constructor_1());
    object!(ts, (CxxVector<std_thread>), |ts| Constructor::construct(
        (ts),
        ()
    ));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                &mut *CxxVector::emplace_back(
                    (&mut ts).bind_lvalue(),
                    (<RvalueRef<FnPtr<fn()>>>::bind(
                        &mut (lambda!(
                            {
                                let b: *mut Bank = &mut b;
                                let i: i32 = i;
                            },
                            || {
                                {
                                    temporary!(__tmp_71: FnPtr<fn()> = ZeroInitialization::zero_init());
                                    ({
                                        temporary!(
                                            __tmp_71 = FnPtr::<fn()>::new(|| {
                                                unsafe {
                                                    (*libcc2rs::LazyStatic::get(&raw mut inits_97))
                                                        .prefix_inc();
                                                }
                                            })
                                        );
                                        call_once_89(
                                            LvalueRef::bind(
                                                &mut (*libcc2rs::LazyStatic::get(&raw mut once_96)),
                                            ),
                                            RvalueRef::bind(&mut __tmp_71),
                                        )
                                    })
                                };
                                Single::get();
                                {
                                    let mut k: i32 = 0;
                                    'loop_: while ((k) < (50)) {
                                        'for_body: {
                                            Bank::add(
                                                LvalueRef::bind(&raw mut (*b)),
                                                ((k) % (5)),
                                                i,
                                            );
                                        }
                                        k.postfix_inc();
                                    }
                                }
                            }
                        )),
                    ),),
                );
            }
            i.postfix_inc();
        }
    }
    {
        let mut __begin1: RandomAccessIterator<std_thread> = (ts).begin();
        let mut __end1: RandomAccessIterator<std_thread> = (ts).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut std_thread =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_thread));
            std_thread::join(LvalueRef::bind(&raw mut (*x)));
        }
    }
    {
        {
            {
                {
                    let mut __tmp_72 = { Bank::get(LvalueRef::bind(&raw mut b), 3) };
                    (*libcc2rs::cout_unsafe()).put((__tmp_72));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((*libcc2rs::LazyStatic::get(&raw mut inits_97)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut out: i32 = 0;
    let mut w: W = W { n: 7 };
    object!(u, (std_thread), |u| {
        temporary!(__tmp_73: MemberFunctionPointer< Option<unsafe fn(LvalueRef<W >,i32 ,LvalueRef<i32 >,)> > = ZeroInitialization::zero_init());
        temporary!(__tmp_74: *mut W = ZeroInitialization::zero_init());
        temporary!(__tmp_75: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_76: *mut i32 = ZeroInitialization::zero_init());
        std_thread::constructor_2_3(
            u,
            RvalueRef::bind(temporary!(
                __tmp_73 = MemberFunctionPointer::new(Some(
                    W::run as unsafe fn(LvalueRef<W>, i32, LvalueRef<i32>)
                ))
            )),
            RvalueRef::bind(temporary!(__tmp_74 = (&mut w as *mut W))),
            RvalueRef::bind(temporary!(__tmp_75 = 6)),
            RvalueRef::bind(temporary!(__tmp_76 = ref_99(LvalueRef::bind(&mut out),))),
        )
    });
    {
        let mut __tmp_77 = { std_thread::joinable(LvalueRef::bind(&raw const u)) };
        (*libcc2rs::cout_unsafe()).put((__tmp_77));
    };
    std_thread::join(LvalueRef::bind(&raw mut u));
    {
        match (({
            (*libcc2rs::cout_unsafe()).put((out));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_78,) => {
                (*__tmp_78).put((std_thread::joinable(LvalueRef::bind(&raw const u))));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(x, (std_thread), |x| {
        temporary!(__tmp_79: FnPtr<fn()> = ZeroInitialization::zero_init());
        std_thread::constructor_2_4(
            x,
            RvalueRef::bind(temporary!(
                __tmp_79 = FnPtr::<fn()>::new(|| {
                    unsafe {
                        (*libcc2rs::LazyThreadLocal::get(&raw mut counter_93)).postfix_inc();
                        log_94();
                        {
                            {
                                (*libcc2rs::cout_unsafe())
                                    .put((*libcc2rs::LazyThreadLocal::get(&raw mut counter_93)));
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                            }
                        };
                    }
                })
            )),
        )
    });
    std_thread::join(LvalueRef::bind(&raw mut x));
    {
        {
            (*libcc2rs::cout_unsafe()).put((*libcc2rs::LazyThreadLocal::get(&raw mut counter_93)));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(a, std_mutex::constructor_1());
    object!(c, std_mutex::constructor_1());
    {
        object!(
            l,
            std_scoped_lock_std_mutex__std_mutex_::constructor_1(
                LvalueRef::bind(&mut a),
                LvalueRef::bind(&mut c)
            )
        );
        {
            {
                let mut __tmp_80 = { std_mutex::try_lock(LvalueRef::bind(&raw mut a)) };
                (*libcc2rs::cout_unsafe()).put((__tmp_80));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    object!(
        ul,
        std_unique_lock_std_mutex_::constructor_3(
            LvalueRef::bind(&mut a),
            (*libcc2rs::LazyStatic::get(&raw mut defer_lock_72))
        )
    );
    object!(
        vl,
        std_unique_lock_std_mutex_::constructor_3(
            LvalueRef::bind(&mut c),
            (*libcc2rs::LazyStatic::get(&raw mut defer_lock_72))
        )
    );
    lock_87(LvalueRef::bind(&mut ul), LvalueRef::bind(&mut vl));
    {
        match (({
            let mut __tmp_82 =
                { std_unique_lock_std_mutex_::owns_lock(LvalueRef::bind(&raw const ul)) };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_82));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_81,) => {
                (*__tmp_81)
                    .put((std_unique_lock_std_mutex_::owns_lock(LvalueRef::bind(&raw const vl))));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    std_unique_lock_std_mutex_::unlock(LvalueRef::bind(&raw mut ul));
    match ::libcc2rs::catch::<()>(&["St12system_error"], || unsafe {
        std_unique_lock_std_mutex_::unlock(LvalueRef::bind(&raw mut ul));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_system_error>("St12system_error") {
                let e: *const std_system_error = __thrown;
                {
                    temporary!(__tmp_85: std_error_condition = ZeroInitialization::zero_init());
                    {
                        match (({
                            {
                                let mut __tmp_84 = {
                                    std_runtime_error::what_virtual(LvalueRef::bind(
                                        &raw const (*e).__base,
                                    ))
                                };
                                (*libcc2rs::cout_unsafe()).put_str(
                                    ::std::ffi::CStr::from_ptr((__tmp_84) as *const libc::c_char)
                                        .to_bytes(),
                                );
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                                &raw mut (*libcc2rs::cout_unsafe())
                            }
                        } as *mut Stream),)
                        {
                            (__tmp_83,) => {
                                (*__tmp_83).put(
                                    ({
                                        let _a: *const std_error_code = ((std_system_error::code(
                                            LvalueRef::bind(&raw const (*e)),
                                        ))
                                        .as_ptr()
                                            as *const std_error_code);
                                        temporary!(
                                            __tmp_85,
                                            std_error_condition::constructor_3_1(
                                                &raw mut __tmp_85,
                                                std_errc_operation_not_permitted
                                            )
                                        );
                                        operator_eq_66(
                                            LvalueRef::bind(_a),
                                            LvalueRef::bind(&mut __tmp_85),
                                        )
                                    }),
                                );
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                        }
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(cv, std_condition_variable::constructor_1());
    {
        temporary!(__tmp_89: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_88: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_91: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_90: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_87 = {
                    (({
                        temporary!(
                            __tmp_88,
                            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_2(
                                &raw mut __tmp_88,
                                LvalueRef::bind(temporary!(__tmp_89 = 5))
                            )
                        );
                        std_condition_variable::wait_for_11_long_struct_std_ratio_1__1000_(
                            LvalueRef::bind(&raw mut cv),
                            LvalueRef::bind(&mut vl),
                            LvalueRef::bind(&mut __tmp_88),
                        )
                    }) == (std_cv_status_timeout))
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_87));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_86,) => {
                    (( * __tmp_86 ) ).put((( { temporary!(__tmp_90, std_chrono_duration_long__std_ratio_1__1000__::constructor_3_2(&raw mut __tmp_90, LvalueRef::bind(temporary!(__tmp_91 = 5 ) )) ); std_condition_variable::wait_for_12_long_struct_std_ratio_1__1000__class__lambda_at_std_thread_cpp_144_28_ ( LvalueRef::bind(&raw mut cv ) , LvalueRef ::bind ( & mut vl ) , LvalueRef ::bind ( & mut __tmp_90 ) , FnPtr::<fn() -> bool >::new ( | | -> bool { unsafe { return false ;
} } ) , ) } ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    let mut none: std_thread_id = <std_thread_id>::default();
    match ((match ((match (((({
        let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
        operator_shl_76(LvalueRef::bind(_os), none)
    })
    .as_ptr() as *mut Stream) as *mut Stream),)
    {
        (__tmp_94,) => {
            (*__tmp_94).put((' ' as libc::c_char));
            &raw mut (*__tmp_94)
        }
    } as *mut Stream),)
    {
        (__tmp_93,) => {
            (*__tmp_93).put(
                (!({
                    let _a: std_thread_id = get_id_77();
                    operator_eq_74(_a, none)
                })),
            );
            &raw mut (*__tmp_93)
        }
    } as *mut Stream),)
    {
        (__tmp_92,) => {
            (*__tmp_92).put(('\n' as libc::c_char));
        }
    };
    object!(r, std_recursive_mutex::constructor_1());
    std_recursive_mutex::lock(LvalueRef::bind(&raw mut r));
    {
        {
            let mut __tmp_95 = { std_recursive_mutex::try_lock(LvalueRef::bind(&raw mut r)) };
            (*libcc2rs::cout_unsafe()).put((__tmp_95));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    std_recursive_mutex::unlock(LvalueRef::bind(&raw mut r));
    std_recursive_mutex::unlock(LvalueRef::bind(&raw mut r));
    object!(tm, std_timed_mutex::constructor_1());
    {
        temporary!(__tmp_98: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_97: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_96 = {
                    ({
                        temporary!(
                            __tmp_97,
                            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_2(
                                &raw mut __tmp_97,
                                LvalueRef::bind(temporary!(__tmp_98 = 1))
                            )
                        );
                        std___cpp2rust_timed_mutex_std_mutex_::try_lock_for_1_long_struct_std_ratio_1__1000_ ( LvalueRef::bind(&raw mut tm . __base ) , LvalueRef ::bind ( & mut __tmp_97 ) , )
                    })
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_96));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    std_mutex::unlock(LvalueRef::bind(&raw mut tm.__base.__base));
    match ::libcc2rs::catch::<()>(&["St12system_error"], || unsafe {
        {
            temporary!(__tmp_99: std_thread = ZeroInitialization::zero_init());
            std_thread::join(LvalueRef::bind(
                &mut (*(temporary!(__tmp_99 = <std_thread>::default()))),
            ))
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_system_error>("St12system_error") {
                let e: *const std_system_error = __thrown;
                {
                    {
                        let mut __tmp_100 = {
                            std_error_code::value(LvalueRef::bind(
                                &raw const (*((std_system_error::code(LvalueRef::bind(
                                    &raw const (*e),
                                )))
                                .as_ptr()
                                    as *const std_error_code)),
                            ))
                        };
                        (*libcc2rs::cout_unsafe()).put((__tmp_100));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        {
            let mut __tmp_101 = { ((std_thread::hardware_concurrency()) > (0_u32)) };
            (*libcc2rs::cout_unsafe()).put((__tmp_101));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(d, (std_thread), |d| {
        temporary!(__tmp_102: FnPtr<fn()> = ZeroInitialization::zero_init());
        std_thread::constructor_2_5(
            d,
            RvalueRef::bind(temporary!(__tmp_102 = FnPtr::<fn()>::new(|| { unsafe {} }))),
        )
    });
    std_thread::detach(LvalueRef::bind(&raw mut d));
    0
}
pub unsafe fn ref_99(object: LvalueRef<i32>) -> *mut i32 {
    let object = (object.as_ptr() as *mut i32);
    return (object).bind_lvalue().as_ptr();
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<FnPtr<fn()>>,), OrphanRuleMarker>
    for std_thread
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<FnPtr<fn()>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut FnPtr<fn()>);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_thread::constructor_2_2(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_thread::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl MoveAssignable for std_shared_lock_std_shared_mutex_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_lock_std_shared_mutex_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_mutex_ref__std_mutex_ref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_mutex_ref__std_mutex_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std_mutex_ref__std_mutex_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_mutex_ref__std_mutex_ref_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_mutex_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_shared_mutex_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_shared_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_unique_lock_std_mutex__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_unique_lock_std_mutex__::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut is_steady_14);
    libcc2rs::LazyStatic::get(&raw mut is_steady_15);
    libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_60);
    libcc2rs::LazyStatic::get(&raw mut defer_lock_72);
    libcc2rs::LazyStatic::get(&raw mut once_96);
    libcc2rs::LazyStatic::get(&raw mut inits_97);
}
