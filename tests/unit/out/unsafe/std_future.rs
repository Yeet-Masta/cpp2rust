#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut num_0: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_2: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { (1000000000 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__1000000000_ {
    __empty: EmptyObject,
}
pub static mut num_4: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { ((1000000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_5: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1000000__1_ {
    __empty: EmptyObject,
}
pub static mut num_6: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { ((1000000000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_7: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1000000000__1_ {
    __empty: EmptyObject,
}
pub static mut num_8: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_9: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__1_ {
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
        (&raw mut (*this).count_).write({ temporary!(__tmp_0: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = duration_cast_10 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_1: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_1 = duration_cast_11 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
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
pub struct std_chrono_duration_long__std_ratio_1__1000__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
        return (*this).count_;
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
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_3: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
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
pub struct std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).since_epoch_).write(std_chrono_duration_long__std_ratio_1__1000000000__::zero ( ) ); } pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d =  d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__  ; (&raw mut (*this).since_epoch_).write(  * d   ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ; return ( * this ) . since_epoch_ ;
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
pub unsafe fn duration_cast_12(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_4: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_4 = if (1000000000 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_10(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_5: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_5 = if (1 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_13(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_6: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_6 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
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
pub unsafe fn duration_cast_11(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_7: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_7 = if (1 as i64) == (1_i64) {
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
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
pub unsafe fn operator_add_14(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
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
                    __tmp_8 = (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_9 = *a)))),
                    )) + (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_10 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_15(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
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
                    __tmp_11 = (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_12 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_13 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_cmp_16(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_14: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_15: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_14 = *a))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_15 = *b))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_17(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_16: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_17: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_16 = *a))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_17 = *b))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_18(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_18: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_19: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_18 = *a))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_19,
                    std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(
                        &raw mut __tmp_19,
                        LvalueRef::bind(b)
                    )
                ))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_19(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_20: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_21: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_20 = *a))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_21,
                    std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_3(
                        &raw mut __tmp_21,
                        LvalueRef::bind(b)
                    )
                ))),
            ))),
        ))
    };
}
pub unsafe fn ceil_20(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let mut t: std_chrono_duration_long__std_ratio_1__1000000000__ =
        duration_cast_10(LvalueRef::bind(d));
    if libcc2rs::is_lt({
        let _a: *const std_chrono_duration_long__std_ratio_1__1000000000__ = &t;
        operator_cmp_18(LvalueRef::bind(_a), LvalueRef::bind(d))
    }) {
        return {
            temporary!(__tmp_22: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_22 = (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const t),
                        )) + (1_i64)
                    )),
                );
                __v
            }
        };
    }
    return t;
}
pub unsafe fn ceil_21(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    let mut t: std_chrono_duration_long__std_ratio_1__1000000000__ =
        duration_cast_11(LvalueRef::bind(d));
    if libcc2rs::is_lt({
        let _a: *const std_chrono_duration_long__std_ratio_1__1000000000__ = &t;
        operator_cmp_19(LvalueRef::bind(_a), LvalueRef::bind(d))
    }) {
        return {
            temporary!(__tmp_23: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_23 = (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const t),
                        )) + (1_i64)
                    )),
                );
                __v
            }
        };
    }
    return t;
}pub unsafe fn operator_add_22 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_25: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_24: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_24 =   { temporary!(__tmp_25 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_14 ( LvalueRef ::bind ( & mut __tmp_25 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_23(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    return {
        temporary!(__tmp_26: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_27: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_26 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_27 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_sub_15(
                LvalueRef::bind(&mut __tmp_26),
                LvalueRef::bind(&mut __tmp_27),
            )
        }
    };
}
pub unsafe fn operator_cmp_24(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    return {
        temporary!(__tmp_28: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_29: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_28 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_29 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_cmp_16(
                LvalueRef::bind(&mut __tmp_28),
                LvalueRef::bind(&mut __tmp_29),
            )
        }
    };
}
pub unsafe fn __read_clock_25(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let mut time: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime(id, &mut time as *mut ::libc::timespec);
    return {
        temporary!(__tmp_30: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_30 = ((time.tv_sec as i64) * (1000000000_i64)) + (time.tv_nsec)
                )),
            );
            __v
        }
    };
}
pub static mut is_steady_26: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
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
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_31: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_31 = __read_clock_25 ( libc::CLOCK_REALTIME , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        return {
            temporary!(__tmp_33: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_32: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_32 = {
                        temporary!(__tmp_33 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) );
                        duration_cast_12(LvalueRef::bind(&mut __tmp_33))
                    }
                ))),
            )) as ::libc::time_t
        };
    }    pub unsafe fn from_time_t ( mut t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_35: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_34: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_34, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_34, LvalueRef::bind(temporary!(__tmp_35, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_35, LvalueRef::bind(& *(&raw const t ).cast::<i64>() )) ) )) ) )) ;
                __v
            }
        };
    }
}
pub static mut is_steady_27: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { true });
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
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_36: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_36 = __read_clock_25 ( libc::CLOCK_MONOTONIC , ) ) )) ;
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_alloc {
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_alloc,
                __base
            ) as *const std_bad_alloc))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_alloc,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_ptr() as *mut std_bad_alloc;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_alloc;
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_array_new_length {
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return (base_ptr!(__p, __base) as *mut std_bad_alloc).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_array_new_length::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_array_new_length,
                __base.__base
            )
                as *const std_bad_array_new_length))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_array_new_length>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_array_new_length,
            __base.__base
        ) as *const std_exception))
    }
}
impl std_bad_array_new_length {
    unsafe fn delete_virtual(__p: *mut std_bad_array_new_length) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_ptr() as *mut std_bad_array_new_length;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_array_new_length;
        return c"std::bad_array_new_length".as_ptr();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_bad_alloc::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_array_new_length;
        std_bad_alloc::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_array_new_length;
        std_bad_alloc::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_28(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> > >,
    object: RvalueRef<
        *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    >,
) {
    let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> >  ;
    let object =  object.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
    (*f).call(LvalueRef::bind(&mut (*(*object))));
    return;
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_29(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> > >,
    object: RvalueRef<*mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,
) {
    let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> >  ;
    let object =  object.as_ptr() as *mut *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ;
    (*f).call(LvalueRef::bind(&mut (*(*object))));
    return;
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_30(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> > >,
    object: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
) {
    let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> >  ;
    let object =  object.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ;
    (*f).call(LvalueRef::bind(&mut (*(*object))));
    return;
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_31(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> > >,
    object: RvalueRef<*mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
) {
    let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> >  ;
    let object =  object.as_ptr() as *mut *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ;
    (*f).call(LvalueRef::bind(&mut (*(*object))));
    return;
}
pub unsafe fn __invoke_32(
    f: RvalueRef<Option<unsafe fn(i32) -> i32>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return (*f).unwrap()(*args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_33(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> > >,
    args: RvalueRef<
        *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    >,
) {
    let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> >  ;
    let args =  args.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
    {
        {
            {
                __cpp2rust_invoke_memfun_deref_28(RvalueRef::bind(f), RvalueRef::bind(args));
                return;
            }
        }
    }
}
pub unsafe fn __invoke_34(
    __return: *mut Vec<libc::c_char>,
    f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32, ParameterObject<Vec<libc::c_char>>)>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<*const libc::c_char>,
) {
    let f = f.as_ptr()
        as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32, ParameterObject<Vec<libc::c_char>>)>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut *const libc::c_char;
    {
        {
            temporary!(__tmp_37: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_37 = {
                        let mut __tmp_38 = { *args_2 };
                        std::slice::from_raw_parts(
                            __tmp_38,
                            (0..).take_while(|&i| *(__tmp_38).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                );
                (*f).call(__return, *args_1, ParameterObject::bind(&mut __tmp_37))
            }
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_35(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> > >,
    args: RvalueRef<*mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,
) {
    let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> >  ;
    let args =  args.as_ptr() as *mut *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ;
    {
        {
            {
                __cpp2rust_invoke_memfun_deref_29(RvalueRef::bind(f), RvalueRef::bind(args));
                return;
            }
        }
    }
}
pub unsafe fn __invoke_36(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_ptr() as *mut FnPtr<fn()>;
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_37(f: RvalueRef<FnPtr<fn() -> i32>>) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<fn() -> i32>;
    {
        return (*f).call();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_38(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> > >,
    args: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
) {
    let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> >  ;
    let args =  args.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ;
    {
        {
            {
                __cpp2rust_invoke_memfun_deref_30(RvalueRef::bind(f), RvalueRef::bind(args));
                return;
            }
        }
    }
}
pub unsafe fn __invoke_39(
    f: LvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let _a: i32 = *args_1;
            let _b: i32 = *args_2;
            (*f).call(_a, _b)
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_40(
    f: RvalueRef<std_packaged_task_int__int__int__>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) {
    let f = f.as_ptr() as *mut std_packaged_task_int__int__int__;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        {
            let _args_0: i32 = *args_1;
            let _args_1: i32 = *args_2;
            std_packaged_task_int__int__int__::operator_call(
                LvalueRef::bind(&raw mut (*f)),
                _args_0,
                _args_1,
            )
        };
        return;
    }
}
pub unsafe fn __invoke_41(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_ptr() as *mut FnPtr<fn()>;
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_42(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_ptr() as *mut FnPtr<fn()>;
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_43(
    f: RvalueRef<FnPtr<fn(ParameterObject<std_stop_token>)>>,
    args: RvalueRef<std_stop_token>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(ParameterObject<std_stop_token>)>;
    let args = args.as_ptr() as *mut std_stop_token;
    {
        {
            temporary!(__tmp_39: std_stop_token = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_39,
                    std_stop_token::constructor_5(&raw mut __tmp_39, RvalueRef::bind(args))
                );
                (*f).call(ParameterObject::bind(&mut __tmp_39))
            }
        };
        return;
    }
}
pub unsafe fn __invoke_44(f: RvalueRef<FnPtr<fn() -> i64>>) -> i64 {
    let f = f.as_ptr() as *mut FnPtr<fn() -> i64>;
    {
        return (*f).call();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_45(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> > >,
    args: RvalueRef<*mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
) {
    let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> >  ;
    let args =  args.as_ptr() as *mut *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ;
    {
        {
            {
                __cpp2rust_invoke_memfun_deref_31(RvalueRef::bind(f), RvalueRef::bind(args));
                return;
            }
        }
    }
}
pub unsafe fn __invoke_r_46(
    f: LvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let _args_1: *mut i32 = args_1;
            let _args_2: *mut i32 = args_2;
            __invoke_39(
                LvalueRef::bind(f),
                RvalueRef::bind(_args_1),
                RvalueRef::bind(_args_2),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_47 {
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
    pub __value32: anon_47,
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_1_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >, ) { let first =  first.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ; _ = <std___cpp2rust_tuple_elements_1_ >::default() ; (&raw mut (*this).element).write(  * first   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_
{
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element:
        *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { }
impl std___cpp2rust_tuple_elements_0__int__const_char_ptr_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: *const [libc::c_char; 2],
    ) {
        let first = first.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__const_char_ptr_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            rest,
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__const_char_ptr_ {
    pub __base: std___cpp2rust_tuple_elements_1__const_char_ptr_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__const_char_ptr_ {}
impl std___cpp2rust_tuple_elements_1__const_char_ptr_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: *const [libc::c_char; 2],
    ) {
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write((*first).as_ptr());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__const_char_ptr_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: *const libc::c_char,
}
impl std___cpp2rust_tuple_elements_1__const_char_ptr_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<*mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >, ) { let first =  first.as_ptr() as *mut *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; _ = <std___cpp2rust_tuple_elements_1_ >::default() ; (&raw mut (*this).element).write(  * first   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { pub __base : EmptyBase< std___cpp2rust_tuple_elements_1_ > , pub element : *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >, ) { let first =  first.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; _ = <std___cpp2rust_tuple_elements_1_ >::default() ; (&raw mut (*this).element).write(  * first   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { pub __base : EmptyBase< std___cpp2rust_tuple_elements_1_ > , pub element : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ , }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { }
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
impl std___cpp2rust_tuple_elements_0__std_stop_token_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<std_stop_token>,
    ) {
        let first = first.as_ptr() as *mut std_stop_token;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        std_stop_token::constructor_5(&raw mut (*this).element, RvalueRef::bind(first));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__std_stop_token_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: std_stop_token,
}
impl std___cpp2rust_tuple_elements_0__std_stop_token_ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_stop_token_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_tuple_elements_0__std_stop_token_;
        std_stop_token::constructor_4(&raw mut (*this).element, LvalueRef::bind(&(*_a0).element));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element));
            }
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_stop_token_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_stop_token_;
        std_stop_token::constructor_5(
            &raw mut (*this).element,
            RvalueRef::bind(&mut (*_a0).element),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element));
            }
        });
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<*mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >, ) { let first =  first.as_ptr() as *mut *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; _ = <std___cpp2rust_tuple_elements_1_ >::default() ; (&raw mut (*this).element).write(  * first   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { pub __base : EmptyBase< std___cpp2rust_tuple_elements_1_ > , pub element : *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ , }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_48(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_49(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >,
) -> LvalueRef<
    *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
> {
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_50(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__const_char_ptr_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__const_char_ptr_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_51(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__const_char_ptr_>,
) -> LvalueRef<*const libc::c_char> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__const_char_ptr_;
    return LvalueRef::bind(&mut (*elements).element);
}pub unsafe fn __cpp2rust_element_52 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >, ) -> LvalueRef<*mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >{
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ;
    return LvalueRef::bind(&mut (*elements).element);
}pub unsafe fn __cpp2rust_element_53 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >, ) -> LvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >{
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_54(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_55(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_56(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_stop_token_>,
) -> LvalueRef<std_stop_token> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_stop_token_;
    return LvalueRef::bind(&mut (*elements).element);
}pub unsafe fn __cpp2rust_element_57 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >, ) -> LvalueRef<*mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >{
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_58(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >>,
) -> LvalueRef<
    Const<
        *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    >,
> {
    let elements =  elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ;
    return LvalueRef::bind(&(*elements).element);
}pub unsafe fn __cpp2rust_element_59 ( elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >>, ) -> LvalueRef<Const<*mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >>{
    let elements =  elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ;
    return LvalueRef::bind(&(*elements).element);
}pub unsafe fn __cpp2rust_element_60 ( elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >>, ) -> LvalueRef<Const<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >>{
    let elements =  elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ;
    return LvalueRef::bind(&(*elements).element);
}pub unsafe fn __cpp2rust_element_61 ( elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >>, ) -> LvalueRef<Const<*mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >>{
    let elements =  elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ;
    return LvalueRef::bind(&(*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple__ {
    __empty: EmptyObject,
}
impl std_tuple__ {
    pub unsafe fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_ptr() as *mut std_tuple__;
        let _a0 = _a0.as_ptr() as *mut std_tuple__;
    }
}
impl std_tuple_int_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<i32>) {
        let values = values.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_,
}
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >, ) { let values =  values.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ; std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr__unusable
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ , }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { unsafe fn __assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; let other =  other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; ( * ((__cpp2rust_element_49 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ ) ) =   * ((__cpp2rust_element_58 ( LvalueRef ::bind ( & ( * other ) . __elements ) , ) ).as_ptr() as *const *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ )   ;
} unsafe fn __assign_moved_30_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; let other =  other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; ( * ((__cpp2rust_element_49 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ ) ) =   * ((__cpp2rust_element_49 ( LvalueRef ::bind ( & mut ( * other ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ )   ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ > { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; let other =  other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::__assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ > { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; let other =  other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::__assign_moved_30_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl std_tuple_int__const_char_ptr_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: *const [libc::c_char; 2],
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int__const_char_ptr_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            values_1,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__const_char_ptr__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__const_char_ptr_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__const_char_ptr_,
}
impl std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<*mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >, ) { let values =  values.as_ptr() as *mut *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std___cpp2rust_async_state_std_basic_string_char___std___cpp2rust_async_call_std_basic_string_char____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr__unusable
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ , }
impl std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { unsafe fn __assign_28_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; let other =  other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; ( * ((__cpp2rust_element_52 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ ) ) =   * ((__cpp2rust_element_59 ( LvalueRef ::bind ( & ( * other ) . __elements ) , ) ).as_ptr() as *const *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ )   ;
} unsafe fn __assign_moved_30_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; let other =  other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; ( * ((__cpp2rust_element_52 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ ) ) =   * ((__cpp2rust_element_52 ( LvalueRef ::bind ( & mut ( * other ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ )   ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ > { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; let other =  other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::__assign_28_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ > { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; let other =  other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::__assign_moved_30_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >, ) { let values =  values.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr__unusable
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ , }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { unsafe fn __assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; let other =  other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; ( * ((__cpp2rust_element_53 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ ) ) =   * ((__cpp2rust_element_60 ( LvalueRef ::bind ( & ( * other ) . __elements ) , ) ).as_ptr() as *const *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ )   ;
} unsafe fn __assign_moved_30_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; let other =  other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; ( * ((__cpp2rust_element_53 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ ) ) =   * ((__cpp2rust_element_53 ( LvalueRef ::bind ( & mut ( * other ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ )   ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ > { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; let other =  other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::__assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ > { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; let other =  other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::__assign_moved_30_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl std_tuple_int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
impl std_tuple_int__int_ {
    unsafe fn __assign_moved_30_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_int__int_;
        let other = other.as_ptr() as *mut std_tuple_int__int_;
        {
            (*((__cpp2rust_element_54(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) = *((__cpp2rust_element_54(LvalueRef::bind(&mut (*other).__elements)))
                .as_ptr() as *mut i32);
            (*((__cpp2rust_element_55(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                *((__cpp2rust_element_55(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
                    as *mut i32)
        };
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__int_>,
    ) -> LvalueRef<std_tuple_int__int_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_tuple_int__int_;
        let other = other.as_ptr() as *mut std_tuple_int__int_;
        std_tuple_int__int_::__assign_moved_30_int_int_0_1(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_tuple_std_stop_token_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<std_stop_token>) {
        let values = values.as_ptr() as *mut std_stop_token;
        std___cpp2rust_tuple_elements_0__std_stop_token_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__elements));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std_stop_token__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_tuple_std_stop_token_ {
    pub __elements: std___cpp2rust_tuple_elements_0__std_stop_token_,
}
impl std_tuple_std_stop_token_ {
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_tuple_std_stop_token_>>) {
        let _a0 = _a0.as_ptr() as *const std_tuple_std_stop_token_;
        std___cpp2rust_tuple_elements_0__std_stop_token_::constructor_6(
            &raw mut (*this).__elements,
            LvalueRef::bind(&(*_a0).__elements),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__elements));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_tuple_std_stop_token_>) {
        let _a0 = _a0.as_ptr() as *mut std_tuple_std_stop_token_;
        std___cpp2rust_tuple_elements_0__std_stop_token_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__elements));
            }
        });
    }
}
impl std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<*mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >, ) { let values =  values.as_ptr() as *mut *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr__unusable
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ , }
impl std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { unsafe fn __assign_28_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; let other =  other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; ( * ((__cpp2rust_element_57 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ ) ) =   * ((__cpp2rust_element_61 ( LvalueRef ::bind ( & ( * other ) . __elements ) , ) ).as_ptr() as *const *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ )   ;
} unsafe fn __assign_moved_30_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; let other =  other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; ( * ((__cpp2rust_element_57 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ ) ) =   * ((__cpp2rust_element_57 ( LvalueRef ::bind ( & mut ( * other ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ )   ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ > { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; let other =  other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::__assign_28_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ > { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; let other =  other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::__assign_moved_30_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
pub unsafe fn get_62(t: LvalueRef<std_tuple_int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int_;
    return LvalueRef::bind(
        (__cpp2rust_element_48(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_63(
    t: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >,
) -> LvalueRef<
    *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
> {
    let t =  t.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ;
    return LvalueRef ::bind (  (__cpp2rust_element_49 ( LvalueRef ::bind ( & mut ( * t ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__   ) ;
}
pub unsafe fn get_64(t: LvalueRef<std_tuple_int__const_char_ptr_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__const_char_ptr_;
    return LvalueRef::bind(
        (__cpp2rust_element_50(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_65(
    t: LvalueRef<std_tuple_int__const_char_ptr_>,
) -> LvalueRef<*const libc::c_char> {
    let t = t.as_ptr() as *mut std_tuple_int__const_char_ptr_;
    return LvalueRef::bind(
        (__cpp2rust_element_51(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut *const libc::c_char,
    );
}pub unsafe fn get_66 ( t: LvalueRef<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >, ) -> LvalueRef<*mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >{
    let t =  t.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ;
    return LvalueRef ::bind (  (__cpp2rust_element_52 ( LvalueRef ::bind ( & mut ( * t ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__   ) ;
}pub unsafe fn get_67 ( t: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >, ) -> LvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >{
    let t =  t.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ;
    return LvalueRef ::bind (  (__cpp2rust_element_53 ( LvalueRef ::bind ( & mut ( * t ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___   ) ;
}
pub unsafe fn get_68(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__int_;
    return LvalueRef::bind(
        (__cpp2rust_element_54(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_69(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__int_;
    return LvalueRef::bind(
        (__cpp2rust_element_55(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_70(t: LvalueRef<std_tuple_std_stop_token_>) -> LvalueRef<std_stop_token> {
    let t = t.as_ptr() as *mut std_tuple_std_stop_token_;
    return LvalueRef::bind(
        (__cpp2rust_element_56(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std_stop_token,
    );
}pub unsafe fn get_71 ( t: LvalueRef<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >, ) -> LvalueRef<*mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >{
    let t =  t.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ;
    return LvalueRef ::bind (  (__cpp2rust_element_57 ( LvalueRef ::bind ( & mut ( * t ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___   ) ;
}
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
pub static mut memory_order_seq_cst_72: libcc2rs::LazyStatic<std_memory_order> =
    libcc2rs::LazyStatic::new(|| unsafe { std_memory_order_seq_cst });
pub unsafe fn __cpp2rust_clear_padding_73(_a0: LvalueRef<bool>) {
    let _a0 = _a0.as_ptr() as *mut bool;
}
pub unsafe fn __cpp2rust_clear_padding_74(_a0: LvalueRef<i32>) {
    let _a0 = _a0.as_ptr() as *mut i32;
}
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<bool>) {
        let value = value.as_ptr() as *mut bool;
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
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__;
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_bool_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn exchange(
        this: LvalueRef<Const<Self>>,
        mut value: bool,
        mut _a1: std_memory_order,
    ) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__;
        return ::libcc2rs::atomic_exchange_unsafe(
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
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_atomic_object_int_::constructor_2(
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
pub struct std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub __base: std___cpp2rust_atomic_object_int_,
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__;
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_int_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__;
        return std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(this),
            *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_72),
        );
    }
}
impl Default for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
                __base: <std___cpp2rust_atomic_object_int_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::constructor_2_1(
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
pub struct std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub __base: std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn fetch_add(
        this: LvalueRef<Const<Self>>,
        mut n: i32,
        mut _a1: std_memory_order,
    ) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__;
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).0
        };
    }
    pub unsafe fn operator_post_inc_8(this: LvalueRef<Const<Self>>, mut _a0: i32) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__;
        return std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_add(
            LvalueRef::bind(this),
            1,
            *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_72),
        );
    }
    pub unsafe fn operator_add_assign(this: LvalueRef<Const<Self>>, mut n: i32) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__;
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).1
        };
    }
}
impl Default for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
                __base:
                    <std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>::default(
                    ),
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
        let value = value.as_ptr() as *mut bool;
        (&raw mut (*this).value_).write(*value);
        {
            __cpp2rust_clear_padding_73(LvalueRef::bind(&mut (*this).value_));
        }
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut bool {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_object_bool_;
        return &mut (*(&raw const (*this).value_).cast_mut()) as *mut bool;
    }
}
impl Default for std___cpp2rust_atomic_object_bool_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_bool_ { value_: false } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_int_ {
    value_: i32,
}
impl std___cpp2rust_atomic_object_int_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        (&raw mut (*this).value_).write(*value);
        {
            __cpp2rust_clear_padding_74(LvalueRef::bind(&mut (*this).value_));
        }
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_object_int_;
        return &mut (*(&raw const (*this).value_).cast_mut()) as *mut i32;
    }
}
impl Default for std___cpp2rust_atomic_object_int_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_int_ { value_: 0_i32 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_bool_ {
    pub __base: std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_int_ {
    pub __base: std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
}
impl std_atomic_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: i32) {
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
}
impl Default for std_atomic_int_ {
    fn default() -> Self {
        unsafe {
            std_atomic_int_ {
                __base:
                    <std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>::default(
                    ),
            }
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
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_logic_error,
            __base
        ) as *const std_exception))
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_ptr() as *mut std_logic_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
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
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.as_ptr() as *const std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_ptr() as *mut std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_logic_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_logic_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_logic_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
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
                what,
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
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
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
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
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
impl std_error_condition {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_errc) {
        this.write({
            temporary!(__tmp_40: std_error_condition = ZeroInitialization::zero_init());
            *(temporary!(__tmp_40 = make_error_condition_80(e,)))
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
            LvalueRef::bind((generic_category_81()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_81()).as_ptr() as *const std_error_category),
            }
        }
    }
}
impl std_error_code {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_future_errc) {
        this.write({
            temporary!(__tmp_41: std_error_code = ZeroInitialization::zero_init());
            *(temporary!(__tmp_41 = make_error_code_82(e,)))
        });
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
            LvalueRef::bind((system_category_83()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_83()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn make_error_condition_80(mut e: std_errc) -> std_error_condition {
    return {
        let mut __v: std_error_condition = ZeroInitialization::zero_init();
        std_error_condition::constructor_2(
            &raw mut __v,
            e as i32,
            LvalueRef::bind((generic_category_81()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
pub unsafe fn operator_eq_84(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_code>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_code;
    let b = b.as_ptr() as *const std_error_code;
    return ({
        let __object = &raw const (*((std_error_code::category(LvalueRef::bind(&raw const (*a))))
            .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            (std_error_code::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category;
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_code::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_code::value(LvalueRef::bind(&raw const (*b)))));
}
pub unsafe fn operator_eq_85(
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
pub unsafe fn operator_eq_86(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_code;
    let b = b.as_ptr() as *const std_error_condition;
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
            temporary!(__tmp_42: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_42 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_85(LvalueRef::bind(&mut __tmp_42), LvalueRef::bind(condition))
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
            let mut __tmp_43 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_43,
                (0..).take_while(|&i| *(__tmp_43).add(i) != 0).count() + 1,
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
            let mut __tmp_44 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_44,
                (0..).take_while(|&i| *(__tmp_44).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_81()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_81() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_87);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_87)).__base);
}
pub unsafe fn system_category_83() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_88);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_88)).__base);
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
            temporary!(__tmp_45: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_45,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_45,)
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
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        {
            temporary!(__tmp_47: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_46: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_46 = {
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
                                __tmp_47,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_47,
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
            temporary!(__tmp_48: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_48 = std::slice::from_raw_parts(
                        what,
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
        let category = category.as_ptr() as *const std_error_category;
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
        let category = category.as_ptr() as *const std_error_category;
        {
            temporary!(__tmp_49: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_49 = std::slice::from_raw_parts(
                        what,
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
        let this = this.as_ptr() as *const std_system_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.as_ptr() as *const std_system_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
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
        let _a0 = _a0.as_ptr() as *mut std_system_error;
        std_runtime_error::constructor_4(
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
static mut category_87: libcc2rs::LazyStatic<std___cpp2rust_generic_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_87,
                )))
            });
            __static
        }
    });
static mut category_88: libcc2rs::LazyStatic<std___cpp2rust_system_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_88,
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
    __empty: EmptyObject,
}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_thread_main,
    ) {
        let this = this.as_ptr() as *const std_default_delete_std___cpp2rust_thread_main_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_thread_main>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_thread_main;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_task_int__int__int__ {
    __empty: EmptyObject,
}
impl std_default_delete_std___cpp2rust_task_int__int__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_task_int__int__int_,
    ) {
        let this = this.as_ptr() as *const std_default_delete_std___cpp2rust_task_int__int__int__;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_task_int__int__int_>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_task_int__int__int_;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: EmptyObject,
}
impl std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Vec<libc::c_char>) {
        let this =  this.as_ptr() as *const std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Vec<libc::c_char>>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_long_ {
    __empty: EmptyObject,
}
impl std_default_delete_long_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i64) {
        let this = this.as_ptr() as *const std_default_delete_long_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i64>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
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
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std___cpp2rust_thread_main , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_thread_main , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_  ; let mut deleter : std_default_delete_std___cpp2rust_thread_main_ = <std_default_delete_std___cpp2rust_thread_main_ >::default() ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
impl std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ { pub unsafe fn constructor_4_1(this: *mut Self, mut p: *mut std___cpp2rust_task_int__int__int_ , _a1: LvalueRef<std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ >, mut _a2: TrueType , ) { let _a1 =  _a1.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_  ; (&raw mut (*this).pointer_).write(p ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_
{
    pub pointer_: *mut std___cpp2rust_task_int__int__int_,
}
impl std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std___cpp2rust_task_int__int__int_ , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_task_int__int__int_ , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_  ; let mut deleter : std_default_delete_std___cpp2rust_task_int__int__int__ = <std_default_delete_std___cpp2rust_task_int__int__int__ >::default() ;
;
;
std_default_delete_std___cpp2rust_task_int__int__int__ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} pub unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ >, ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_  ; let other =  other.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_  ; let mut p : *mut std___cpp2rust_task_int__int__int_ = ( * this ) . pointer_ ;
;
;
( * this ) . pointer_ = ( * other ) . pointer_ ;
( * other ) . pointer_ = p ;
} }
impl Default for std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ { fn default() -> Self { unsafe { std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ { pointer_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    pub pointer_: *mut Vec<libc::c_char>,
}
impl std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut Vec<libc::c_char> , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  ; let mut deleter : std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ = <std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ;
;
;
std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} pub unsafe fn __reset ( this: LvalueRef<Self> , mut p : *mut Vec<libc::c_char> , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  ; let mut old : *mut Vec<libc::c_char> = ( * this ) . pointer_ ;
;
;
( * this ) . pointer_ = p ;
if ! ( ( old ).is_null() ) { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
} } }
impl Default for std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn default() -> Self { unsafe { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pointer_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_long_ptr__std_default_delete_long___true_ {
    pub pointer_: *mut i64,
}
impl std___unique_ptr_data_long_ptr__std_default_delete_long___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i64) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_long_ptr__std_default_delete_long___true_;
        let mut deleter: std_default_delete_long_ = <std_default_delete_long_>::default();
        std_default_delete_long_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i64) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_long_ptr__std_default_delete_long___true_;
        let mut old: *mut i64 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_long_ptr__std_default_delete_long___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
}
impl Default for std___unique_ptr_data_long_ptr__std_default_delete_long___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_long_ptr__std_default_delete_long___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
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
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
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
        let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ { pub unsafe fn construct_1(this: *mut Self, ) { (&raw mut (*this).data_).write(<std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ >::default() ); } }
impl std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ { pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut std___cpp2rust_task_int__int__int_ , ) { std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_::constructor_2(&raw mut (*this).data_, p ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ { data_ : std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ , }
impl std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ { pub unsafe fn constructor_6(this: *mut Self, other: RvalueRef<std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ >, ) { let other =  other.as_ptr() as *mut std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___  ; std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_task_int__int__int_ { let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___  ; return ( * this ) . data_ . pointer_ ;
} pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_task_int__int__int_ { let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___  ; let mut p : *mut std___cpp2rust_task_int__int__int_ = ( * this ) . data_ . pointer_ ;
;
;
( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
return p ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ >, ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___  ; let other =  other.as_ptr() as *mut std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___  ;   { let _other: *mut std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_  = & mut ( * other ) . data_ ; std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_::__swap ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , LvalueRef ::bind ( _other ) , ) }   ;
} }
impl Destructible for std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___  ; if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) {   { let _p: *mut std___cpp2rust_task_int__int__int_  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) }   ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct(this: *mut Self, ) { (&raw mut (*this).data_).write(<std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { data_ : std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *const std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return LvalueRef ::bind ( & mut ( * ( * this ) . data_ . pointer_ ) ) ;
} pub unsafe fn reset ( this: LvalueRef<Self> , mut p : *mut Vec<libc::c_char> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , p , ) ;
} }
impl Destructible for std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) {   { let _p: *mut Vec<libc::c_char>  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) }   ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_unique_ptr_long__std_default_delete_long__ {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_long_ptr__std_default_delete_long___true_>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_long__std_default_delete_long__ {
    data_: std___unique_ptr_data_long_ptr__std_default_delete_long___true_,
}
impl std_unique_ptr_long__std_default_delete_long__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i64> {
        let this = this.as_ptr() as *const std_unique_ptr_long__std_default_delete_long__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut i64) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_long__std_default_delete_long__;
        std___unique_ptr_data_long_ptr__std_default_delete_long___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_long__std_default_delete_long__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_long__std_default_delete_long__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i64 = (*this).data_.pointer_;
                std___unique_ptr_data_long_ptr__std_default_delete_long___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_shared_ptr_std___cpp2rust_stop_state_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_stop_state) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_stop_state_::__new_block_40_struct_std___cpp2rust_stop_state ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_stop_state_::__share_this_44_struct_std___cpp2rust_stop_state(
            LvalueRef::bind(this),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_stop_state_ {
    pointer_: *mut std___cpp2rust_stop_state,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_stop_state_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_stop_state_>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_stop_state_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_stop_state_>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_stop_state_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_stop_state_>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_stop_state_;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_stop_state_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_stop_state {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_stop_state_;
        return (*this).pointer_;
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_stop_state {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_stop_state_;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_stop_state_;
        return !(((*this).pointer_).is_null());
    }
    unsafe fn __new_block_40_struct_std___cpp2rust_stop_state(
        mut p: *mut std___cpp2rust_stop_state,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_stop_state>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_stop_state_ = Box::leak(
                        Box::new(<std___pointer_block_std___cpp2rust_stop_state_>::zero_init()),
                    );
                    std___pointer_block_std___cpp2rust_stop_state_::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_struct_std___cpp2rust_stop_state_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std___cpp2rust_stop_state,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_stop_state_;
    }
    unsafe fn __share_this_44_struct_std___cpp2rust_stop_state(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_stop_state,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_stop_state_;
        std_shared_ptr_std___cpp2rust_stop_state_::__share_43_struct_std___cpp2rust_stop_state_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_stop_state_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_stop_state_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_stop_state_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_stop_state_>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_stop_state_> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_stop_state_;
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_stop_state_;
        {
            temporary!(__tmp_50: std_shared_ptr_std___cpp2rust_stop_state_ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_stop_state_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_50,
                        std_shared_ptr_std___cpp2rust_stop_state_::constructor_10(
                            &raw mut __tmp_50,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_stop_state_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_stop_state_>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_stop_state_> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_stop_state_;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_stop_state_;
        {
            temporary!(__tmp_51: std_shared_ptr_std___cpp2rust_stop_state_ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_stop_state_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_51,
                        std_shared_ptr_std___cpp2rust_stop_state_::constructor_12(
                            &raw mut __tmp_51,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_std___cpp2rust_stop_state_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std___cpp2rust_stop_state_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_void__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_void_) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_void__::__new_block_40_class_std___cpp2rust_future_state_void_ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_void__::__share_this_44_class_std___cpp2rust_future_state_void_ ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_future_state_void__ {
    pointer_: *mut std___cpp2rust_future_state_void_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_future_state_void__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_void_> {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_future_state_void_ {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
        return !(((*this).pointer_).is_null());
    }
    unsafe fn __new_block_40_class_std___cpp2rust_future_state_void_(
        mut p: *mut std___cpp2rust_future_state_void_,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_future_state_void_>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_future_state_void__ =
                        Box::leak(Box::new(
                            <std___pointer_block_std___cpp2rust_future_state_void__>::zero_init(),
                        ));
                    std___pointer_block_std___cpp2rust_future_state_void__::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_class_std___cpp2rust_future_state_void__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std___cpp2rust_future_state_void_,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_future_state_void_(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_future_state_void_,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        std_shared_ptr_std___cpp2rust_future_state_void__::__share_43_class_std___cpp2rust_future_state_void__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_void__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_void__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
        {
            temporary!(__tmp_52: std_shared_ptr_std___cpp2rust_future_state_void__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_void__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_52,
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_10(
                            &raw mut __tmp_52,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_void__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        {
            temporary!(__tmp_53: std_shared_ptr_std___cpp2rust_future_state_void__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_void__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_53,
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(
                            &raw mut __tmp_53,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_void__ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std___cpp2rust_future_state_void__ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    ) {
        (&raw mut (*this).pointer_)
            .write(base_ptr!(p, __base) as *mut std___cpp2rust_future_state_int_);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___ ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        mut p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    ) {
        (&raw mut (*this).pointer_)
            .write(base_ptr!(p, __base) as *mut std___cpp2rust_future_state_int_);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___ ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_3_3(this: *mut Self, mut p: *mut std___cpp2rust_future_state_int_) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_future_state_int_ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_future_state_int_ ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_3_4(
        this: *mut Self,
        mut p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___,
    ) {
        (&raw mut (*this).pointer_)
            .write(base_ptr!(p, __base) as *mut std___cpp2rust_future_state_int_);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____ ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_3_5(
        this: *mut Self,
        mut p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___,
    ) {
        (&raw mut (*this).pointer_)
            .write(base_ptr!(p, __base) as *mut std___cpp2rust_future_state_int_);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____ ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_future_state_int__ {
    pointer_: *mut std___cpp2rust_future_state_int_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_future_state_int_ {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        return !(((*this).pointer_).is_null());
    }
    pub unsafe fn reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____void(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        {
            temporary!(__tmp_54: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_54,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_1(
                            &raw mut __tmp_54,
                            p
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____void(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        {
            temporary!(__tmp_55: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_55,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_2(
                            &raw mut __tmp_55,
                            p
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____void(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        {
            temporary!(__tmp_56: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_56,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_4(
                            &raw mut __tmp_56,
                            p
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____void(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        {
            temporary!(__tmp_57: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_57,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_5(
                            &raw mut __tmp_57,
                            p
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    unsafe fn __new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___(
        mut p : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(  ( ::std::mem::size_of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>() ) > ( 0_usize )   , "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ >::zero_init()));
                    std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::constructor_1(__p, p ) ;
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___(
        mut p : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(  ( ::std::mem::size_of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>() ) > ( 0_usize )   , "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ >::zero_init()));
                    std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::constructor_1(__p, p ) ;
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __new_block_40_class_std___cpp2rust_future_state_int_(
        mut p: *mut std___cpp2rust_future_state_int_,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_future_state_int_>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_future_state_int__ =
                        Box::leak(Box::new(
                            <std___pointer_block_std___cpp2rust_future_state_int__>::zero_init(),
                        ));
                    std___pointer_block_std___cpp2rust_future_state_int__::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____(
        mut p : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(  ( ::std::mem::size_of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>() ) > ( 0_usize )   , "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ >::zero_init()));
                    std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::constructor_1(__p, p ) ;
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____(
        mut p : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(  ( ::std::mem::size_of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>() ) > ( 0_usize )   , "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ >::zero_init()));
                    std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::constructor_1(__p, p ) ;
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
    }
    unsafe fn __share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
    }
    unsafe fn __share_43_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std___cpp2rust_future_state_int_,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
    }
    unsafe fn __share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
    }
    unsafe fn __share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_future_state_int_(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_future_state_int_,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        {
            temporary!(__tmp_58: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_58,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                            &raw mut __tmp_58,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        {
            temporary!(__tmp_59: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_59,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                            &raw mut __tmp_59,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std___cpp2rust_future_state_int__ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , ) { (&raw mut (*this).pointer_).write( base_ptr!(p , __base) as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___   ); (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_block_40_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( p , FalseType , ) ); std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__share_this_44_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( LvalueRef::bind(this ) , p , ) ;
} }
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , ) { (&raw mut (*this).pointer_).write( base_ptr!(p , __base) as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___   ); (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_block_40_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( p , FalseType , ) ); std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__share_this_44_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( LvalueRef::bind(this ) , p , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pointer_ : *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ , block_ : *mut std___control_block , }
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other =  other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; (&raw mut (*this).pointer_).write(( * other ) . pointer_ ); (&raw mut (*this).block_).write(( * other ) . block_ ); std___control_block::acquire ( ( * this ) . block_ , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other =  other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; (&raw mut (*this).pointer_).write(( * other ) . pointer_ ); (&raw mut (*this).block_).write(( * other ) . block_ ); ( * other ) . pointer_ = std::ptr::null_mut() ;
( * other ) . block_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this =  this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let other =  other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; swap((& mut ( * this ) . pointer_ ).bind_lvalue(), (& mut ( * other ) . pointer_ ).bind_lvalue()) ;
swap((& mut ( * this ) . block_ ).bind_lvalue(), (& mut ( * other ) . block_ ).bind_lvalue()) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this =  this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return LvalueRef ::bind ( & mut ( * ( * this ) . pointer_ ) ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this =  this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return ( * this ) . pointer_ ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return ! ( ( ( * this ) . pointer_ ).is_null() ) ;
} pub unsafe fn reset_26_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____void ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , ) { let this =  this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; { temporary!(__tmp_60: std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_60, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3_1(&raw mut __tmp_60, p ) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , ) } ;
} pub unsafe fn reset_26_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____void ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , ) { let this =  this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; { temporary!(__tmp_61: std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_61, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3_2(&raw mut __tmp_61, p ) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , ) } ;
} unsafe fn __new_block_40_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( mut p : *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , mut _a1 : FalseType , ) -> *mut std___control_block { const _: () = assert!(true, "!is_void<U>::value"); ;
;
const _: () = assert!(  ( ::std::mem::size_of::<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>() ) > ( 0_usize )   , "sizeof(U) > 0"); ;
;
match ::libcc2rs::catch::<*mut std___control_block >(&["...", ], || unsafe { return ::libcc2rs::Flow::Return (  base_ptr!({ let __p: *mut std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ >::zero_init())); std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::constructor_1(__p, p ) ;
__p } , __base) as *mut std___control_block   ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Ok(::libcc2rs::Flow::Return(__value)) => { return __value ;
} Err(__caught) => { { { let __p = p ; if !__p.is_null() { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
panic!("ub: non-void function does not return a value") } unsafe fn __new_block_40_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( mut p : *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , mut _a1 : FalseType , ) -> *mut std___control_block { const _: () = assert!(true, "!is_void<U>::value"); ;
;
const _: () = assert!(  ( ::std::mem::size_of::<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>() ) > ( 0_usize )   , "sizeof(U) > 0"); ;
;
match ::libcc2rs::catch::<*mut std___control_block >(&["...", ], || unsafe { return ::libcc2rs::Flow::Return (  base_ptr!({ let __p: *mut std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ >::zero_init())); std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::constructor_1(__p, p ) ;
__p } , __base) as *mut std___control_block   ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Ok(::libcc2rs::Flow::Return(__value)) => { return __value ;
} Err(__caught) => { { { let __p = p ; if !__p.is_null() { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
panic!("ub: non-void function does not return a value") } unsafe fn __share_43_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____struct_std_integral_constant__Bool__false_ ( this: LvalueRef<Self> , mut _a0 : *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , mut _a1 : FalseType , mut _a2 : i64 , ) { let this =  this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; } unsafe fn __share_43_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____struct_std_integral_constant__Bool__false_ ( this: LvalueRef<Self> , mut _a0 : *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , mut _a1 : FalseType , mut _a2 : i64 , ) { let this =  this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; } unsafe fn __share_this_44_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , ) { let this =  this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__share_43_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
} unsafe fn __share_this_44_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , ) { let this =  this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__share_43_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
} }
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; std___control_block::release ( ( * this ) . block_ , ) ;
} }
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this =  this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let other =  other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; { temporary!(__tmp_62: std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_62, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_10(&raw mut __tmp_62, LvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , ) } ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this =  this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let other =  other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; { temporary!(__tmp_63: std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_63, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(&raw mut __tmp_63, RvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , ) } ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { unsafe { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pointer_ : std::ptr::null_mut() , block_ : std::ptr::null_mut() , } } } }
impl std_shared_ptr_std___cpp2rust_future_state_long__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___,
    ) {
        (&raw mut (*this).pointer_)
            .write(base_ptr!(p, __base) as *mut std___cpp2rust_future_state_long_);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_long__::__new_block_40_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_long__::__share_this_44_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____ ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_long__ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        mut p: *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___,
    ) {
        (&raw mut (*this).pointer_)
            .write(base_ptr!(p, __base) as *mut std___cpp2rust_future_state_long_);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_long__::__new_block_40_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_long__::__share_this_44_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____ ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_future_state_long__ {
    pointer_: *mut std___cpp2rust_future_state_long_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_future_state_long__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_long__>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_long__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_long__>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_long__>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_long_> {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_long__;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_future_state_long_ {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_long__;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_long__;
        return !(((*this).pointer_).is_null());
    }
    pub unsafe fn reset_26_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____void(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        {
            temporary!(__tmp_64: std_shared_ptr_std___cpp2rust_future_state_long__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_long__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_64,
                        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_3_1(
                            &raw mut __tmp_64,
                            p
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn reset_26_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____void(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        {
            temporary!(__tmp_65: std_shared_ptr_std___cpp2rust_future_state_long__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_long__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_65,
                        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_3_2(
                            &raw mut __tmp_65,
                            p
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    unsafe fn __new_block_40_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____(
        mut p : *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(  ( ::std::mem::size_of::<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>() ) > ( 0_usize )   , "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ >::zero_init()));
                    std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::constructor_1(__p, p ) ;
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __new_block_40_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____(
        mut p : *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(  ( ::std::mem::size_of::<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>() ) > ( 0_usize )   , "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ >::zero_init()));
                    std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::constructor_1(__p, p ) ;
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
    }
    unsafe fn __share_43_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        std_shared_ptr_std___cpp2rust_future_state_long__::__share_43_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        std_shared_ptr_std___cpp2rust_future_state_long__::__share_43_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_long__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_long__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_long__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_long__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_long__;
        {
            temporary!(__tmp_66: std_shared_ptr_std___cpp2rust_future_state_long__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_long__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_66,
                        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_10(
                            &raw mut __tmp_66,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_long__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_long__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_long__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        {
            temporary!(__tmp_67: std_shared_ptr_std___cpp2rust_future_state_long__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_long__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_67,
                        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(
                            &raw mut __tmp_67,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_long__ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std___cpp2rust_future_state_long__ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut std___cpp2rust_future_state_int_ref_,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int_ref__::__new_block_40_class_std___cpp2rust_future_state_int_ref_ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int_ref__::__share_this_44_class_std___cpp2rust_future_state_int_ref_ ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    pointer_: *mut std___cpp2rust_future_state_int_ref_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int_ref__>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int_ref__>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int_ref__>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_int_ref_> {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_future_state_int_ref_ {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        return !(((*this).pointer_).is_null());
    }
    unsafe fn __new_block_40_class_std___cpp2rust_future_state_int_ref_(
        mut p: *mut std___cpp2rust_future_state_int_ref_,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_future_state_int_ref_>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_future_state_int_ref__ =
                        Box::leak(Box::new(
                            <std___pointer_block_std___cpp2rust_future_state_int_ref__>::zero_init(
                            ),
                        ));
                    std___pointer_block_std___cpp2rust_future_state_int_ref__::constructor_1(
                        __p, p,
                    );
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_class_std___cpp2rust_future_state_int_ref__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std___cpp2rust_future_state_int_ref_,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int_ref__;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_future_state_int_ref_(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_future_state_int_ref_,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        std_shared_ptr_std___cpp2rust_future_state_int_ref__::__share_43_class_std___cpp2rust_future_state_int_ref__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int_ref__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int_ref__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        {
            temporary!(__tmp_68: std_shared_ptr_std___cpp2rust_future_state_int_ref__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int_ref__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_68,
                        std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_10(
                            &raw mut __tmp_68,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int_ref__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int_ref__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        {
            temporary!(__tmp_69: std_shared_ptr_std___cpp2rust_future_state_int_ref__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int_ref__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_69,
                        std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_12(
                            &raw mut __tmp_69,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___control_block {
    pub __vptr: VPtr<std___control_block_VTable>,
    pub uses: i64,
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___control_block, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___control_block),
    pub __destroy: unsafe fn(*mut std___control_block),
    pub dispose: unsafe fn(LvalueRef<std___control_block>),
    pub deleter: unsafe fn(
        LvalueRef<std___control_block>,
        LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .dispose;
        __f(this)
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .deleter;
        __f(this, __a0)
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_ptr() as *mut std___control_block;
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write(1_i64);
        (&raw mut (*this).weak_uses).write(1_i64);
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *mut std___control_block;
        let _a0 = _a0.as_ptr() as *const std_type_info;
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn acquire_used(mut block: *mut std___control_block) -> bool {
        if (block).is_null() {
            return false;
        }
        let mut uses: i64 = ::libcc2rs::atomic_load_unsafe(&mut (*block).uses as *mut i64);
        'loop_: while (uses) != (0_i64) {
            if ::libcc2rs::atomic_compare_exchange_unsafe(
                &mut (*block).uses as *mut i64,
                &mut uses as *mut i64,
                (uses) + (1_i64),
            ) {
                return true;
            }
        }
        return false;
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = __p as *mut std___control_block;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.as_ptr() as *const std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_stop_state_ {
    pub __base: std___control_block,
    pointer_: *mut std___cpp2rust_stop_state,
}
impl std___pointer_block_std___cpp2rust_stop_state_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_stop_state_>(
            c"St15__pointer_blockISt21__cpp2rust_stop_stateE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_stop_state_,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_stop_state_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_stop_state_>()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_stop_state_,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_stop_state_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_stop_state_,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_stop_state_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std___cpp2rust_stop_state_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_std___cpp2rust_stop_state_,
                __base
            )
                as *mut std___pointer_block_std___cpp2rust_stop_state_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_stop_state_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std___cpp2rust_stop_state_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std___cpp2rust_stop_state_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_stop_state_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_stop_state_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_stop_state_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_stop_state_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_stop_state_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_stop_state) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_stop_state_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_stop_state_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_stop_state_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_stop_state_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_stop_state_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_stop_state_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_stop_state_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_stop_state_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___
{
    pub __base: std___control_block,
    pointer_:
        *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
}
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(c"St15__pointer_blockISt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiPFiiEJiEEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  , __base) as *mut std___control_block  ), ) } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>) { let __p =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ , }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiPFiiEJiEEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  , __base) as *mut std___control_block  ), ) } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>) { let __p =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , }
impl std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(c"St15__pointer_blockISt22__cpp2rust_async_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEESt21__cpp2rust_async_callIS6_Z4mainE3$_0JiPKcEEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base) as *mut std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base) as *mut std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base) as *mut std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base) as *mut std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  , __base) as *mut std___control_block  ), ) } }
impl std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>) { let __p =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ >>, ) { let _a0 =  _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , }
impl std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEESt21__cpp2rust_async_callIS6_Z4mainE3$_0JiPKcEEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  , __base) as *mut std___control_block  ), ) } }
impl std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>) { let __p =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ >>, ) { let _a0 =  _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_future_state_int__ {
    pub __base: std___control_block,
    pointer_: *mut std___cpp2rust_future_state_int_,
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_int__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIiEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_int__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_int__>()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_int__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_int__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std___cpp2rust_future_state_int__::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std___cpp2rust_future_state_int__,
                    __base
                ) as *mut std___pointer_block_std___cpp2rust_future_state_int__,
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_future_state_int__) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        let __p = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_int_) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_future_state_int__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ , }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(c"St15__pointer_blockISt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  , __base) as *mut std___control_block  ), ) } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>) { let __p =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ >>, ) { let _a0 =  _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ , }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  , __base) as *mut std___control_block  ), ) } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>) { let __p =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ >>, ) { let _a0 =  _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_future_state_void__ {
    pub __base: std___control_block,
    pointer_: *mut std___cpp2rust_future_state_void_,
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_void__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIvEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_void__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_void__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_void__>(
                )
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_void__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_void__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_void__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_void__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std___cpp2rust_future_state_void__::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std___cpp2rust_future_state_void__,
                    __base
                ) as *mut std___pointer_block_std___cpp2rust_future_state_void__,
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_void__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_void__,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_future_state_void__) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_void__>,
    ) {
        let __p = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_void__;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_void_) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_void__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_void__;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_void__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_future_state_void__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_void__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_void__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_void__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_void__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ , }
impl std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(c"St15__pointer_blockISt22__cpp2rust_async_stateIlSt21__cpp2rust_async_callIlZ4mainE3$_0JEEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  , __base) as *mut std___control_block  ), ) } }
impl std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>) { let __p =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ >>, ) { let _a0 =  _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ , }
impl std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateIlSt21__cpp2rust_async_callIlZ4mainE3$_0JEEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  , __base) as *mut std___control_block  ), ) } }
impl std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>) { let __p =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ >>, ) { let _a0 =  _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_future_state_int_ref__ {
    pub __base: std___control_block,
    pointer_: *mut std___cpp2rust_future_state_int_ref_,
}
impl std___pointer_block_std___cpp2rust_future_state_int_ref__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_int_ref__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIRiEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int_ref__,
                __base
            )
                as *mut std___pointer_block_std___cpp2rust_future_state_int_ref__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_int_ref__>(
                )
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int_ref__,
                __base
            )
                as *mut std___pointer_block_std___cpp2rust_future_state_int_ref__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int_ref__,
                __base
            )
                as *mut std___pointer_block_std___cpp2rust_future_state_int_ref__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std___cpp2rust_future_state_int_ref__::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std___cpp2rust_future_state_int_ref__,
                    __base
                ) as *mut std___pointer_block_std___cpp2rust_future_state_int_ref__,
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int_ref__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int_ref__,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int_ref__ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_future_state_int_ref__) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int_ref__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int_ref__>,
    ) {
        let __p = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int_ref__;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int_ref__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_int_ref_) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int_ref__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int_ref__;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_int_ref__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_future_state_int_ref__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int_ref__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_int_ref__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int_ref__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int_ref__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_std___cpp2rust_stop_state_ {}
impl std_shared_ptr_std___cpp2rust_future_state_void__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std_shared_ptr_std___cpp2rust_future_state_long__ {}
impl std_shared_ptr_std___cpp2rust_future_state_long__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int_ref__ {}
pub unsafe fn make_shared_89(__return: *mut std_shared_ptr_std___cpp2rust_stop_state_) {
    let mut p: *mut std___cpp2rust_stop_state = {
        let __p: *mut std___cpp2rust_stop_state =
            Box::leak(Box::new(<std___cpp2rust_stop_state>::zero_init()));
        std___cpp2rust_stop_state::constructor_1(__p);
        __p
    };
    std_shared_ptr_std___cpp2rust_stop_state_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_90(__return: *mut std_shared_ptr_std___cpp2rust_future_state_int__) {
    let mut p: *mut std___cpp2rust_future_state_int_ = {
        let __p: *mut std___cpp2rust_future_state_int_ =
            Box::leak(Box::new(<std___cpp2rust_future_state_int_>::zero_init()));
        std___cpp2rust_future_state_int_::constructor_1(__p);
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_3(__return, p);
    return;
}
pub unsafe fn make_shared_91(__return: *mut std_shared_ptr_std___cpp2rust_future_state_void__) {
    let mut p: *mut std___cpp2rust_future_state_void_ = {
        let __p: *mut std___cpp2rust_future_state_void_ =
            Box::leak(Box::new(<std___cpp2rust_future_state_void_>::zero_init()));
        std___cpp2rust_future_state_void_::constructor_1(__p);
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_92(__return: *mut std_shared_ptr_std___cpp2rust_future_state_int_ref__) {
    let mut p: *mut std___cpp2rust_future_state_int_ref_ = {
        let __p: *mut std___cpp2rust_future_state_int_ref_ =
            Box::leak(Box::new(<std___cpp2rust_future_state_int_ref_>::zero_init()));
        std___cpp2rust_future_state_int_ref_::constructor_1(__p);
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_3_1(__return, p);
    return;
}
pub unsafe fn operator_eq_93(
    a: LvalueRef<Const<std_shared_ptr_std___cpp2rust_stop_state_>>,
    b: LvalueRef<Const<std_shared_ptr_std___cpp2rust_stop_state_>>,
) -> bool {
    let a = a.as_ptr() as *const std_shared_ptr_std___cpp2rust_stop_state_;
    let b = b.as_ptr() as *const std_shared_ptr_std___cpp2rust_stop_state_;
    return (std_shared_ptr_std___cpp2rust_stop_state_::get(LvalueRef::bind(&raw const (*a))))
        == (std_shared_ptr_std___cpp2rust_stop_state_::get(LvalueRef::bind(&raw const (*b))));
}
pub unsafe fn operator_eq_94(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_stop_state_>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_shared_ptr_std___cpp2rust_stop_state_;
    return !(std_shared_ptr_std___cpp2rust_stop_state_::to_bool(LvalueRef::bind(&raw const (*p))));
}
pub unsafe fn operator_eq_95(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
    return !(std_shared_ptr_std___cpp2rust_future_state_void__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn operator_eq_96(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
    return !(std_shared_ptr_std___cpp2rust_future_state_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn operator_eq_97(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p =  p.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    return ! ( std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::to_bool ( LvalueRef::bind(&raw const ( * p ) ) , ) ) ;
}
pub unsafe fn operator_eq_98(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_long__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_long__;
    return !(std_shared_ptr_std___cpp2rust_future_state_long__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn operator_eq_99(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int_ref__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int_ref__;
    return !(std_shared_ptr_std___cpp2rust_future_state_int_ref__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn __cpp2rust_check_thread_100(mut error: i32) {
    if (error) != (0) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind((generic_category_81()).as_ptr() as *const std_error_category),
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
pub unsafe fn __cpp2rust_system_time_101(
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> ::libc::timespec {
    let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    let left: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_71: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_70: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_70 = {
                    let _a: *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = time ;
                    temporary!(__tmp_71 = std_chrono_steady_clock::now());
                    operator_sub_23(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_71))
                }
            );
            duration_cast_13(LvalueRef::bind(&mut __tmp_70))
        }
    };
    let mut ns: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_73: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_72: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_72 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_73 = std_chrono_system_clock::now ( ) ) ) ) ) , ) );
            duration_cast_13(LvalueRef::bind(&mut __tmp_72))
        }
    };
    if {
        temporary!(__tmp_74: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::is_gt({
            let _a: *const std_chrono_duration_long__std_ratio_1__1000000000__ = &left;
            temporary!(__tmp_74 = std_chrono_duration_long__std_ratio_1__1000000000__::zero());
            operator_cmp_16(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_74))
        })
    } {
        std_chrono_duration_long__std_ratio_1__1000000000__::operator_add_assign(
            LvalueRef::bind(&raw mut ns),
            LvalueRef::bind(&left),
        );
    }
    let mut result: ::libc::timespec = std::mem::zeroed();
    result.tv_sec = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
        &raw const ns,
    ))) / (1000000000_i64)) as ::libc::time_t;
    result.tv_nsec = (std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
        &raw const ns,
    ))) % (1000000000_i64);
    return result;
}pub unsafe fn __cpp2rust_deadline_102 ( time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let time = time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_75: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_76: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_75 = std_chrono_steady_clock::now());
            temporary!(__tmp_76 = ceil_20(LvalueRef::bind(time),));
            operator_add_22(
                LvalueRef::bind(&mut __tmp_75),
                LvalueRef::bind(&mut __tmp_76),
            )
        }
    };
}pub unsafe fn __cpp2rust_deadline_103 ( time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let time = time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
    return {
        temporary!(__tmp_77: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_78: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_77 = std_chrono_steady_clock::now());
            temporary!(__tmp_78 = ceil_21(LvalueRef::bind(time),));
            operator_add_22(
                LvalueRef::bind(&mut __tmp_77),
                LvalueRef::bind(&mut __tmp_78),
            )
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_defer_lock_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_try_to_lock_t {
    __empty: EmptyObject,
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
        __cpp2rust_check_thread_100(libc::pthread_mutex_lock(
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
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_lock_guard_std_mutex_;
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_thread_exit_action {
    pub __vptr: VPtr<std___cpp2rust_thread_exit_action_VTable>,
    pub next: *mut std___cpp2rust_thread_exit_action,
}
pub struct std___cpp2rust_thread_exit_action_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_thread_exit_action, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_thread_exit_action),
    pub __destroy: unsafe fn(*mut std___cpp2rust_thread_exit_action),
    pub run: unsafe fn(LvalueRef<std___cpp2rust_thread_exit_action>),
}
impl std___cpp2rust_thread_exit_action {
    const __VTABLE_0: std___cpp2rust_thread_exit_action_VTable =
        std___cpp2rust_thread_exit_action_VTable {
            __type: TypeInfo::of::<std___cpp2rust_thread_exit_action>(
                c"St29__cpp2rust_thread_exit_action",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            run: |__this| pure_virtual_call(),
        };
    pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_exit_action>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_thread_exit_action))
            .__vptr
            .get()
            .run;
        __f(this)
    }
}
impl std___cpp2rust_thread_exit_action {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_exit_action) {
        let __p = __p as *mut std___cpp2rust_thread_exit_action;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_action {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_exit_action>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_thread_exit_action;
        let __p = __p as *mut std___cpp2rust_thread_exit_action;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_action {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_exit_action>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_thread_exit_action;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_exit_action::__VTABLE_0));
        (&raw mut (*this).next).write((*_a0).next);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_exit_action::__VTABLE_0));
        (&raw mut (*this).next).write(std::ptr::null_mut());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    pub __base: std___cpp2rust_thread_exit_action,
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    const __VTABLE_0: std___cpp2rust_thread_exit_action_VTable = std___cpp2rust_thread_exit_action_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>(c"St27__cpp2rust_thread_exit_callIZNSt18__cpp2rust_promiseIvE21finish_at_thread_exitEvEUlvE_E"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_exit_call__lambda_at_future_400_31__, __base) as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_exit_call__lambda_at_future_400_31__, __base) as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_exit_call__lambda_at_future_400_31__, __base) as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, | unsafe { std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_exit_action  , std___cpp2rust_thread_exit_call__lambda_at_future_400_31__, __base) as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__  ), ) },};
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>,
    ) {
        std___cpp2rust_thread_exit_action::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__,
            __base
        )
            as *mut std___cpp2rust_thread_exit_action))
    }
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_exit_action;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>,
    ) {
        let __p = this.as_ptr() as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_exit_action;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        std___cpp2rust_thread_exit_action::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__;
        (*this).f_.call();
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_thread_exit_call__lambda_at_future_400_31__;
        std___cpp2rust_thread_exit_action::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__;
        std___cpp2rust_thread_exit_action::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_thread_exit_actions {
    pub first: *mut std___cpp2rust_thread_exit_action,
}
impl std___cpp2rust_thread_exit_actions {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for std___cpp2rust_thread_exit_actions {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_thread_exit_actions;
        'loop_: while !(((*this).first).is_null()) {
            let mut action: *mut std___cpp2rust_thread_exit_action = (*this).first;
            (*this).first = (*action).next;
            std___cpp2rust_thread_exit_action::run_virtual(LvalueRef::bind(&raw mut (*action)));
            {
                let __p = action;
                if !__p.is_null() {
                    let __p = __p as *mut std___cpp2rust_thread_exit_action;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
        }
    }
}
impl Default for std___cpp2rust_thread_exit_actions {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_thread_exit_actions {
                first: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn __cpp2rust_at_thread_exit_104(mut f: FnPtr<fn()>) {
    &mut **libcc2rs::LazyThreadLocal::get(&raw mut actions_105);
    let mut action: *mut std___cpp2rust_thread_exit_action = base_ptr!(
        {
            let __p: *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ = Box::leak(
                Box::new(<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>::zero_init()),
            );
            std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::constructor_1(
                __p,
                RvalueRef::bind(&mut f),
            );
            __p
        },
        __base
    )
        as *mut std___cpp2rust_thread_exit_action;
    (*action).next = (*&mut **libcc2rs::LazyThreadLocal::get(&raw mut actions_105)).first;
    (*&mut **libcc2rs::LazyThreadLocal::get(&raw mut actions_105)).first = action;
}
static mut actions_105: libcc2rs::LazyThreadLocal<Box<std___cpp2rust_thread_exit_actions>> =
    libcc2rs::LazyThreadLocal::new(|| unsafe {
        {
            let __static: Box<std___cpp2rust_thread_exit_actions> =
                Box::new(<std___cpp2rust_thread_exit_actions>::default());
            libcc2rs::register_thread_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &mut **libcc2rs::LazyThreadLocal::get(&raw mut actions_105),
                ))
            });
            __static
        }
    });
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
        let mutex = mutex.as_ptr() as *mut std_mutex;
        (&raw mut (*this).mutex_).write(mutex);
        (&raw mut (*this).owns_).write(false);
        std_unique_lock_std_mutex_::lock(LvalueRef::bind(this));
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        std_unique_lock_std_mutex_::check(LvalueRef::bind((this).cast_const()));
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = true;
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        if !((*this).owns_) {
            __cpp2rust_check_thread_100(libc::EPERM);
        }
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = false;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std_mutex {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        let mut mutex: *mut std_mutex = (*this).mutex_;
        (*this).mutex_ = std::ptr::null_mut();
        (*this).owns_ = false;
        return mutex;
    }
    pub unsafe fn mutex(this: LvalueRef<Const<Self>>) -> *mut std_mutex {
        let this = this.as_ptr() as *const std_unique_lock_std_mutex_;
        return (*this).mutex_;
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_unique_lock_std_mutex_;
        if ((*this).mutex_).is_null() {
            __cpp2rust_check_thread_100(libc::EPERM);
        }
        if (*this).owns_ {
            __cpp2rust_check_thread_100(libc::EDEADLK);
        }
    }
}
impl Destructible for std_unique_lock_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        if (*this).owns_ {
            std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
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
impl std___cpp2rust_thread_main {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_main) {
        let __p = __p as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_thread_main;
        let __p = __p as *mut std___cpp2rust_thread_main;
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
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_thread_main;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> > >, values: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >, ) { let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> >  ; let values =  values.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ; std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(  * f   ); std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { pub __base : std___cpp2rust_thread_main , f_ : MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> > , args_ : std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiPFiiEJiEEEFvvEJPS5_EE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ;  ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, | unsafe { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ), ) },}; pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  , __base) as *mut std___cpp2rust_thread_main  ), ) } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ ) { let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>) { let __p =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { pub unsafe fn run ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::call_3_0 ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0_ >::default() , ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ; std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } unsafe fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  ;   { let _f: *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> >  = & mut ( * this ) . f_ ; let _args: *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  =  (get_63 ( LvalueRef ::bind ( & mut ( * this ) . args_ ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__   ; __invoke_33 ( RvalueRef ::bind ( _f ) , RvalueRef ::bind ( _args ) , ) }   ;
} }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> > >, values: RvalueRef<*mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >, ) { let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> >  ; let values =  values.as_ptr() as *mut *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(  * f   ); std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { pub __base : std___cpp2rust_thread_main , f_ : MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> > , args_ : std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEESt21__cpp2rust_async_callIS6_Z4mainE3$_0JiPKcEEEFvvEJPSC_EE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ;  ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, | unsafe { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ), ) },}; pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  , __base) as *mut std___cpp2rust_thread_main  ), ) } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ ) { let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>) { let __p =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { pub unsafe fn run ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::call_3_0 ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0_ >::default() , ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ; std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } unsafe fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  ;   { let _f: *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> >  = & mut ( * this ) . f_ ; let _args: *mut *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  =  (get_66 ( LvalueRef ::bind ( & mut ( * this ) . args_ ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__   ; __invoke_35 ( RvalueRef ::bind ( _f ) , RvalueRef ::bind ( _args ) , ) }   ;
} }
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__::__VTABLE_0,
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
pub struct std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__::run(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___cpp2rust_thread_main,
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
                    __base
                )
                    as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
            ))
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
            __base
        )
            as *mut std___cpp2rust_thread_main))
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>,
    ) {
        let __p =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__;
        std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__;
        __invoke_36(RvalueRef::bind(&mut (*this).f_));
    }
}
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> > >, values: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >, ) { let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> >  ; let values =  values.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(  * f   ); std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { pub __base : std___cpp2rust_thread_main , f_ : MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> > , args_ : std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEFvvEJPS4_EE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ;  ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, | unsafe { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ), ) },}; pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  , __base) as *mut std___cpp2rust_thread_main  ), ) } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ ) { let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>) { let __p =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { pub unsafe fn run ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::call_3_0 ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0_ >::default() , ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ; std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } unsafe fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  ;   { let _f: *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> >  = & mut ( * this ) . f_ ; let _args: *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  =  (get_67 ( LvalueRef ::bind ( & mut ( * this ) . args_ ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___   ; __invoke_38 ( RvalueRef ::bind ( _f ) , RvalueRef ::bind ( _args ) , ) }   ;
} }
impl std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        f: RvalueRef<std_packaged_task_int__int__int__>,
        values_1: RvalueRef<i32>,
        values_2: RvalueRef<i32>,
    ) {
        let f = f.as_ptr() as *mut std_packaged_task_int__int__int__;
        let values_1 = values_1.as_ptr() as *mut i32;
        let values_2 = values_2.as_ptr() as *mut i32;
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_::__VTABLE_0,
        ));
        std_packaged_task_int__int__int__::constructor_4(&raw mut (*this).f_, RvalueRef::bind(f));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
        std_tuple_int__int_::constructor_3_1(
            &raw mut (*this).args_,
            RvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
pub struct std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    pub __base: std___cpp2rust_thread_main,
    f_: std_packaged_task_int__int__int__,
    args_: std_tuple_int__int_,
}
impl std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_,
        >(c"St22__cpp2rust_thread_callISt13packaged_taskIFiiiEEJiiEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_,
                __base
            )
                as *mut std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_,
                __base
            )
                as *mut std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_,
                __base
            )
                as *mut std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_, __base) as *mut std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_  ), )
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *mut std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_,
            __base
        )
            as *mut std___cpp2rust_thread_main))
    }
}
impl std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_;
        std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_::call_3_0_1(
            LvalueRef::bind(this),
            <std___cpp2rust_indices_0__1_>::default(),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_::__VTABLE_0,
        ));
        std_packaged_task_int__int__int__::constructor_4(
            &raw mut (*this).f_,
            RvalueRef::bind(&mut (*_a0).f_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3_0_1(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0__1_) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_;
        {
            let _f: *mut std_packaged_task_int__int__int__ = &mut (*this).f_;
            let _args_1: *mut i32 =
                (get_68(LvalueRef::bind(&mut (*this).args_))).as_ptr() as *mut i32;
            let _args_2: *mut i32 =
                (get_69(LvalueRef::bind(&mut (*this).args_))).as_ptr() as *mut i32;
            __invoke_40(
                RvalueRef::bind(_f),
                RvalueRef::bind(_args_1),
                RvalueRef::bind(_args_2),
            )
        };
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__::run(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___cpp2rust_thread_main,
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
                    __base
                )
                    as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
            ))
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
            __base
        )
            as *mut std___cpp2rust_thread_main))
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>,
    ) {
        let __p =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__;
        std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__;
        __invoke_41(RvalueRef::bind(&mut (*this).f_));
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__::__VTABLE_0,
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
pub struct std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__::run(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___cpp2rust_thread_main,
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
                    __base
                )
                    as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
            ))
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
            __base
        )
            as *mut std___cpp2rust_thread_main))
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>,
    ) {
        let __p =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__;
        std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__;
        __invoke_42(RvalueRef::bind(&mut (*this).f_));
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        f: RvalueRef<FnPtr<fn(ParameterObject<std_stop_token>)>>,
        values: RvalueRef<std_stop_token>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(ParameterObject<std_stop_token>)>;
        let values = values.as_ptr() as *mut std_stop_token;
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
        std_tuple_std_stop_token_::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).args_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn(ParameterObject<std_stop_token>)>,
    args_: std_tuple_std_stop_token_,
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JSt10stop_tokenEE"),
        __cast: |__this, __type| unsafe {
            let __p =  derived_ptr!(__this, std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_, __base) as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_  ;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_, __base) as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_, __base) as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_, __base) as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_  ), )
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_,
        >,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_  , __base) as *mut std___cpp2rust_thread_main  ), )
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_;
        std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_::call_3_0(
            LvalueRef::bind(this),
            <std___cpp2rust_indices_0_>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        std_tuple_std_stop_token_::constructor_4(
            &raw mut (*this).args_,
            LvalueRef::bind(&(*_a0).args_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).args_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        std_tuple_std_stop_token_::constructor_5(
            &raw mut (*this).args_,
            RvalueRef::bind(&mut (*_a0).args_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).args_));
            }
        });
    }
    unsafe fn call_3_0(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0_) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_;
        {
            let _f: *mut FnPtr<fn(ParameterObject<std_stop_token>)> = &mut (*this).f_;
            let _args: *mut std_stop_token =
                (get_70(LvalueRef::bind(&mut (*this).args_))).as_ptr() as *mut std_stop_token;
            __invoke_43(RvalueRef::bind(_f), RvalueRef::bind(_args))
        };
    }
}
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> > >, values: RvalueRef<*mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >, ) { let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> >  ; let values =  values.as_ptr() as *mut *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(  * f   ); std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { pub __base : std___cpp2rust_thread_main , f_ : MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> > , args_ : std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateIlSt21__cpp2rust_async_callIlZ4mainE3$_0JEEEFvvEJPS4_EE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ;  ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, | unsafe { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ), ) },}; pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  , __base) as *mut std___cpp2rust_thread_main  ), ) } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ ) { let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>) { let __p =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { pub unsafe fn run ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::call_3_0 ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0_ >::default() , ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ; std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } unsafe fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  ;   { let _f: *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> >  = & mut ( * this ) . f_ ; let _args: *mut *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  =  (get_71 ( LvalueRef ::bind ( & mut ( * this ) . args_ ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___   ; __invoke_45 ( RvalueRef ::bind ( _f ) , RvalueRef ::bind ( _args ) , ) }   ;
} }
pub unsafe fn __cpp2rust_run_thread_106(mut main: *mut ::libc::c_void) -> *mut ::libc::c_void {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(  main as *mut std___cpp2rust_thread_main   ));
    std___cpp2rust_thread_main::run_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(&raw const owner ) , ) ) ) , ) ;
    return std::ptr::null_mut();
}
impl std_thread {
    pub unsafe fn constructor_2_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_100 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_106 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        f: RvalueRef<std_packaged_task_int__int__int__>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let f = f.as_ptr() as *mut std_packaged_task_int__int__int__;
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_  = Box::leak(Box::new(<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ >::zero_init())); std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_::constructor_1_1(__p, RvalueRef::bind(f ), RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_100 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_106 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> > >,
        args: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,
    ) {
        let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> >  ;
        let args =  args.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  = Box::leak(Box::new(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >::zero_init())); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::constructor_1_1(__p, RvalueRef::bind(f ), RvalueRef::bind(args )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_100 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_106 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_4(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> > >,
        args: RvalueRef<*mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,
    ) {
        let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> >  ;
        let args =  args.as_ptr() as *mut *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  = Box::leak(Box::new(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >::zero_init())); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::constructor_1_1(__p, RvalueRef::bind(f ), RvalueRef::bind(args )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_100 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_106 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_5(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> > >,
        args: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
    ) {
        let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> >  ;
        let args =  args.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  = Box::leak(Box::new(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >::zero_init())); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::constructor_1_1(__p, RvalueRef::bind(f ), RvalueRef::bind(args )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_100 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_106 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_6(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_100 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_106 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_7(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_100 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_106 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_8(
        this: *mut Self,
        f: RvalueRef<FnPtr<fn(ParameterObject<std_stop_token>)>>,
        args: RvalueRef<std_stop_token>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(ParameterObject<std_stop_token>)>;
        let args = args.as_ptr() as *mut std_stop_token;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ >::zero_init())); std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_::constructor_1_1(__p, RvalueRef::bind(f ), RvalueRef::bind(args )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_100 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_106 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_9(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> > >,
        args: RvalueRef<*mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
    ) {
        let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> >  ;
        let args =  args.as_ptr() as *mut *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  = Box::leak(Box::new(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >::zero_init())); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::constructor_1_1(__p, RvalueRef::bind(f ), RvalueRef::bind(args )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_100 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_106 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
pub unsafe fn operator_eq_107(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_) == (b.thread_);
}
pub unsafe fn operator_cmp_108(
    mut a: std_thread_id,
    mut b: std_thread_id,
) -> libcc2rs::StrongOrdering {
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.thread_), &(b.thread_)));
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
        let other = other.as_ptr() as *mut std_thread;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = this.as_ptr() as *mut std_thread;
        let other = other.as_ptr() as *mut std_thread;
        swap(
            (&mut (*this).id_).bind_lvalue(),
            (&mut (*other).id_).bind_lvalue(),
        );
    }
    pub unsafe fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_thread;
        return !({
            let _a: std_thread_id = (*this).id_;
            operator_eq_107(_a, <std_thread_id>::default())
        });
    }
    pub unsafe fn join(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_100(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_join((*this).id_.thread_, std::ptr::null_mut())
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn detach(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_100(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_detach((*this).id_.thread_)
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.as_ptr() as *const std_thread;
        return (*this).id_;
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr() as *mut std_thread;
        return (*this).id_.thread_;
    }
    pub unsafe fn hardware_concurrency() -> u32 {
        return (libc::sysconf((84_u32) as i32)) as u32;
    }
}
impl Destructible for std_thread {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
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
        let this = this.as_ptr() as *mut std_thread;
        let other = other.as_ptr() as *mut std_thread;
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
pub unsafe fn get_id_109() -> std_thread_id {
    return {
        let mut __v: std_thread_id = ZeroInitialization::zero_init();
        std_thread_id::constructor_2(&raw mut __v, libc::pthread_self());
        __v
    };
}
pub unsafe fn yield_110() {
    libc::sched_yield();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_nostopstate_t {
    __empty: EmptyObject,
}
pub static mut nostopstate_111: libcc2rs::LazyStatic<std_nostopstate_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_nostopstate_t>::default() });
#[repr(C)]
#[derive(
    TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable,
)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_stop_callback {
    pub __vptr: VPtr<std___cpp2rust_stop_callback_VTable>,
    pub next: *mut std___cpp2rust_stop_callback,
    pub previous: *mut std___cpp2rust_stop_callback,
    pub registered: bool,
}
pub struct std___cpp2rust_stop_callback_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_stop_callback, ::std::any::TypeId) -> *mut (),
    pub run: unsafe fn(LvalueRef<std___cpp2rust_stop_callback>),
}
impl std___cpp2rust_stop_callback {
    const __VTABLE_0: std___cpp2rust_stop_callback_VTable = std___cpp2rust_stop_callback_VTable {
        __type: TypeInfo::of::<std___cpp2rust_stop_callback>(c"St24__cpp2rust_stop_callback"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        run: |__this| pure_virtual_call(),
    };
    pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_stop_callback>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_stop_callback))
            .__vptr
            .get()
            .run;
        __f(this)
    }
}
impl std___cpp2rust_stop_callback {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_stop_callback::__VTABLE_0));
        (&raw mut (*this).next).write(std::ptr::null_mut());
        (&raw mut (*this).previous).write(std::ptr::null_mut());
        (&raw mut (*this).registered).write(false);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_stop_callback>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_stop_callback;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_stop_callback::__VTABLE_0));
        (&raw mut (*this).next).write((*_a0).next);
        (&raw mut (*this).previous).write((*_a0).previous);
        (&raw mut (*this).registered).write((*_a0).registered);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std___cpp2rust_stop_state {
    pub mutex_: std_mutex,
    pub requested: bool,
    pub sources: i32,
    pub requester: std_thread_id,
    pub first: *mut std___cpp2rust_stop_callback,
    pub running: *mut std___cpp2rust_stop_callback,
}
impl std___cpp2rust_stop_state {
    pub unsafe fn request(this: LvalueRef<Self>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_stop_state;
        std_mutex::lock(LvalueRef::bind(&raw mut (*this).mutex_));
        if (*this).requested {
            std_mutex::unlock(LvalueRef::bind(&raw mut (*this).mutex_));
            return false;
        }
        (*this).requested = true;
        (*this).requester = get_id_109();
        'loop_: while !(((*this).first).is_null()) {
            let mut callback: *mut std___cpp2rust_stop_callback = (*this).first;
            std___cpp2rust_stop_state::remove(LvalueRef::bind(this), callback);
            (*this).running = callback;
            std_mutex::unlock(LvalueRef::bind(&raw mut (*this).mutex_));
            std___cpp2rust_stop_callback::run_virtual(LvalueRef::bind(&raw mut (*callback)));
            std_mutex::lock(LvalueRef::bind(&raw mut (*this).mutex_));
            (*this).running = std::ptr::null_mut();
        }
        std_mutex::unlock(LvalueRef::bind(&raw mut (*this).mutex_));
        return true;
    }
    pub unsafe fn add(
        this: LvalueRef<Self>,
        mut callback: *mut std___cpp2rust_stop_callback,
    ) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_stop_state;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).requested {
            return true;
        }
        if ((*this).sources) == (0) {
            return false;
        }
        (*callback).next = (*this).first;
        if !(((*this).first).is_null()) {
            (*(*this).first).previous = callback;
        }
        (*this).first = callback;
        (*callback).registered = true;
        return false;
    }
    pub unsafe fn erase(this: LvalueRef<Self>, mut callback: *mut std___cpp2rust_stop_callback) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_stop_state;
        std_mutex::lock(LvalueRef::bind(&raw mut (*this).mutex_));
        if (*callback).registered {
            std___cpp2rust_stop_state::remove(LvalueRef::bind(this), callback);
        }
        'loop_: while (((*this).running) == (callback))
            && (!({
                let _a: std_thread_id = (*this).requester;
                operator_eq_107(_a, get_id_109())
            }))
        {
            std_mutex::unlock(LvalueRef::bind(&raw mut (*this).mutex_));
            yield_110();
            std_mutex::lock(LvalueRef::bind(&raw mut (*this).mutex_));
        }
        std_mutex::unlock(LvalueRef::bind(&raw mut (*this).mutex_));
    }
    pub unsafe fn remove(this: LvalueRef<Self>, mut callback: *mut std___cpp2rust_stop_callback) {
        let this = this.as_ptr() as *mut std___cpp2rust_stop_state;
        if !(((*callback).previous).is_null()) {
            (*(*callback).previous).next = (*callback).next;
        } else {
            (*this).first = (*callback).next;
        }
        if !(((*callback).next).is_null()) {
            (*(*callback).next).previous = (*callback).previous;
        }
        (*callback).next = std::ptr::null_mut();
        (*callback).previous = std::ptr::null_mut();
        (*callback).registered = false;
    }
    pub unsafe fn is_requested(this: LvalueRef<Self>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_stop_state;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        return (*this).requested;
    }
    pub unsafe fn is_possible(this: LvalueRef<Self>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_stop_state;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        return ((*this).requested) || (((*this).sources) > (0));
    }
    pub unsafe fn add_source(this: LvalueRef<Self>, mut n: i32) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_stop_state;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).sources += n;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
            }
        });
        (&raw mut (*this).requested).write(false);
        (&raw mut (*this).sources).write(0);
        (&raw mut (*this).requester).write(<std_thread_id>::default());
        (&raw mut (*this).first).write(std::ptr::null_mut());
        (&raw mut (*this).running).write(std::ptr::null_mut());
    }
}
impl std_stop_callback__lambda_at_std_future_cpp_87_33__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        token: LvalueRef<Const<std_stop_token>>,
        callback: RvalueRef<FnPtr<fn()>>,
    ) {
        let token = token.as_ptr() as *const std_stop_token;
        let callback = callback.as_ptr() as *mut FnPtr<fn()>;
        std___cpp2rust_stop_callback::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_stop_callback__lambda_at_std_future_cpp_87_33__::__VTABLE_0,
        ));
        (&raw mut (*this).callback_).write((*callback).move_from());
        std_shared_ptr_std___cpp2rust_stop_state_::constructor_10(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*token).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        if (!({
            let _p: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*this).state_;
            operator_eq_94(LvalueRef::bind(_p), std::ptr::null_mut())
        })) && ({
            let __object = &raw mut (*std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(
                LvalueRef::bind(&raw const (*this).state_),
            ));
            let _callback: *mut std___cpp2rust_stop_callback =
                &mut (*this).__base as *mut std___cpp2rust_stop_callback;
            std___cpp2rust_stop_state::add(LvalueRef::bind(__object), _callback)
        }) {
            std_stop_callback__lambda_at_std_future_cpp_87_33__::run_virtual(LvalueRef::bind(this));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_stop_callback__lambda_at_std_future_cpp_87_33__ {
    pub __base: std___cpp2rust_stop_callback,
    callback_: FnPtr<fn()>,
    state_: std_shared_ptr_std___cpp2rust_stop_state_,
}
impl std_stop_callback__lambda_at_std_future_cpp_87_33__ {
    const __VTABLE_0: std___cpp2rust_stop_callback_VTable = std___cpp2rust_stop_callback_VTable {
        __type: TypeInfo::of::<std_stop_callback__lambda_at_std_future_cpp_87_33__>(
            c"St13stop_callbackIZZ4mainENK3$_0clESt10stop_tokenEUlvE_E",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std_stop_callback__lambda_at_std_future_cpp_87_33__,
                __base
            ) as *mut std_stop_callback__lambda_at_std_future_cpp_87_33__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        run: |__this| unsafe {
            std_stop_callback__lambda_at_std_future_cpp_87_33__::run(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___cpp2rust_stop_callback,
                std_stop_callback__lambda_at_std_future_cpp_87_33__,
                __base
            )
                as *mut std_stop_callback__lambda_at_std_future_cpp_87_33__))
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std_stop_callback__lambda_at_std_future_cpp_87_33__>,
    ) {
        std___cpp2rust_stop_callback::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std_stop_callback__lambda_at_std_future_cpp_87_33__,
            __base
        )
            as *mut std___cpp2rust_stop_callback))
    }
}
impl std_stop_callback__lambda_at_std_future_cpp_87_33__ {
    unsafe fn run(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_stop_callback__lambda_at_std_future_cpp_87_33__;
        (*this).callback_.call();
    }
}
impl Destructible for std_stop_callback__lambda_at_std_future_cpp_87_33__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_stop_callback__lambda_at_std_future_cpp_87_33__;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_stop_callback__lambda_at_std_future_cpp_87_33__::__VTABLE_0,
        ));
        if !({
            let _p: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*this).state_;
            operator_eq_94(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            {
                let __object =
                    &raw mut (*std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(
                        LvalueRef::bind(&raw const (*this).state_),
                    ));
                let _callback: *mut std___cpp2rust_stop_callback =
                    &mut (*this).__base as *mut std___cpp2rust_stop_callback;
                std___cpp2rust_stop_state::erase(LvalueRef::bind(__object), _callback)
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_stop_token {
    state_: std_shared_ptr_std___cpp2rust_stop_state_,
}
impl std_stop_token {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_stop_token>) {
        let this = this.as_ptr() as *mut std_stop_token;
        let other = other.as_ptr() as *mut std_stop_token;
        {
            let _other: *mut std_shared_ptr_std___cpp2rust_stop_state_ = &mut (*other).state_;
            std_shared_ptr_std___cpp2rust_stop_state_::swap(
                LvalueRef::bind(&raw mut (*this).state_),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn stop_requested(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_stop_token;
        return (!({
            let _p: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*this).state_;
            operator_eq_94(LvalueRef::bind(_p), std::ptr::null_mut())
        })) && (std___cpp2rust_stop_state::is_requested(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(LvalueRef::bind(
                &raw const (*this).state_,
            ))),
        )));
    }
    pub unsafe fn stop_possible(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_stop_token;
        return (!({
            let _p: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*this).state_;
            operator_eq_94(LvalueRef::bind(_p), std::ptr::null_mut())
        })) && (std___cpp2rust_stop_state::is_possible(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(LvalueRef::bind(
                &raw const (*this).state_,
            ))),
        )));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_stop_token>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_stop_token;
        let other = other.as_ptr() as *const std_stop_token;
        return {
            let _a: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*this).state_;
            let _b: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*other).state_;
            operator_eq_93(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    unsafe fn constructor_2(
        this: *mut Self,
        state: LvalueRef<Const<std_shared_ptr_std___cpp2rust_stop_state_>>,
    ) {
        let state = state.as_ptr() as *const std_shared_ptr_std___cpp2rust_stop_state_;
        std_shared_ptr_std___cpp2rust_stop_state_::constructor_10(
            &raw mut (*this).state_,
            LvalueRef::bind(state),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_stop_token>>) {
        let _a0 = _a0.as_ptr() as *const std_stop_token;
        std_shared_ptr_std___cpp2rust_stop_state_::constructor_10(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_stop_token>) {
        let _a0 = _a0.as_ptr() as *mut std_stop_token;
        std_shared_ptr_std___cpp2rust_stop_state_::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
}
impl Default for std_stop_token {
    fn default() -> Self {
        unsafe {
            std_stop_token {
                state_: <std_shared_ptr_std___cpp2rust_stop_state_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_stop_source {
    state_: std_shared_ptr_std___cpp2rust_stop_state_,
}
impl std_stop_source {
    pub unsafe fn constructor_1(this: *mut Self) {
        make_shared_89(&raw mut (*this).state_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        std___cpp2rust_stop_state::add_source(
            LvalueRef::bind(
                &raw mut (*std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(
                    LvalueRef::bind(&raw const (*this).state_),
                )),
            ),
            1,
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: std_nostopstate_t) {
        (&raw mut (*this).state_).write(<std_shared_ptr_std___cpp2rust_stop_state_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_stop_source>>) {
        let other = other.as_ptr() as *const std_stop_source;
        std_shared_ptr_std___cpp2rust_stop_state_::constructor_10(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*other).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        if !({
            let _p: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*this).state_;
            operator_eq_94(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            std___cpp2rust_stop_state::add_source(
                LvalueRef::bind(
                    &raw mut (*std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(
                        LvalueRef::bind(&raw const (*this).state_),
                    )),
                ),
                1,
            );
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_stop_source>) {
        let other = other.as_ptr() as *mut std_stop_source;
        std_shared_ptr_std___cpp2rust_stop_state_::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*other).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_stop_source>) {
        let this = this.as_ptr() as *mut std_stop_source;
        let other = other.as_ptr() as *mut std_stop_source;
        {
            let _other: *mut std_shared_ptr_std___cpp2rust_stop_state_ = &mut (*other).state_;
            std_shared_ptr_std___cpp2rust_stop_state_::swap(
                LvalueRef::bind(&raw mut (*this).state_),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn get_token(this: LvalueRef<Const<Self>>, __return: *mut std_stop_token) {
        let this = this.as_ptr() as *const std_stop_source;
        std_stop_token::constructor_2(__return, LvalueRef::bind(&(*this).state_));
        return;
    }
    pub unsafe fn stop_possible(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_stop_source;
        return !({
            let _p: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*this).state_;
            operator_eq_94(LvalueRef::bind(_p), std::ptr::null_mut())
        });
    }
    pub unsafe fn stop_requested(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_stop_source;
        return (!({
            let _p: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*this).state_;
            operator_eq_94(LvalueRef::bind(_p), std::ptr::null_mut())
        })) && (std___cpp2rust_stop_state::is_requested(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(LvalueRef::bind(
                &raw const (*this).state_,
            ))),
        )));
    }
    pub unsafe fn request_stop(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std_stop_source;
        return (!({
            let _p: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*this).state_;
            operator_eq_94(LvalueRef::bind(_p), std::ptr::null_mut())
        })) && (std___cpp2rust_stop_state::request(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(LvalueRef::bind(
                &raw const (*this).state_,
            ))),
        )));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_stop_source>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_stop_source;
        let other = other.as_ptr() as *const std_stop_source;
        return {
            let _a: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*this).state_;
            let _b: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*other).state_;
            operator_eq_93(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
}
impl Destructible for std_stop_source {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_stop_source;
        if !({
            let _p: *const std_shared_ptr_std___cpp2rust_stop_state_ = &(*this).state_;
            operator_eq_94(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            std___cpp2rust_stop_state::add_source(
                LvalueRef::bind(
                    &raw mut (*std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(
                        LvalueRef::bind(&raw const (*this).state_),
                    )),
                ),
                -1_i32,
            );
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
    }
}
impl CopyAssignable for std_stop_source {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_stop_source>>,
    ) -> LvalueRef<std_stop_source> {
        let this = this.as_ptr() as *mut std_stop_source;
        let other = other.as_ptr() as *const std_stop_source;
        {
            temporary!(__tmp_79: std_stop_source = ZeroInitialization::zero_init());
            std_stop_source::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_79,
                        std_stop_source::constructor_3(&raw mut __tmp_79, LvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_stop_source {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_stop_source>,
    ) -> LvalueRef<std_stop_source> {
        let this = this.as_ptr() as *mut std_stop_source;
        let other = other.as_ptr() as *mut std_stop_source;
        {
            temporary!(__tmp_80: std_stop_source = ZeroInitialization::zero_init());
            std_stop_source::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_80,
                        std_stop_source::constructor_4(&raw mut __tmp_80, RvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_stop_callback__lambda_at_std_future_cpp_87_33__ {}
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
        let this = this.as_ptr() as *mut std_condition_variable;
        libc::pthread_cond_signal(&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
    pub unsafe fn notify_all(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        libc::pthread_cond_broadcast(&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
    pub unsafe fn wait(this: LvalueRef<Self>, lock: LvalueRef<std_unique_lock_std_mutex_>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        let lock = lock.as_ptr() as *mut std_unique_lock_std_mutex_;
        libc::pthread_cond_wait(
            &mut (*this).cond_ as *mut ::libc::pthread_cond_t,
            std_mutex::native_handle(LvalueRef::bind(
                &raw mut (*std_unique_lock_std_mutex_::mutex(LvalueRef::bind(&raw const (*lock)))),
            )),
        );
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_cond_t {
        let this = this.as_ptr() as *mut std_condition_variable;
        return &mut (*this).cond_ as *mut ::libc::pthread_cond_t;
    }
    pub unsafe fn wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_cv_status {
        let this = this.as_ptr() as *mut std_condition_variable;
        let lock = lock.as_ptr() as *mut std_unique_lock_std_mutex_;
        let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        let mut end: ::libc::timespec = __cpp2rust_system_time_101(LvalueRef::bind(time));
        libc::pthread_cond_timedwait(
            &mut (*this).cond_ as *mut ::libc::pthread_cond_t,
            std_mutex::native_handle(LvalueRef::bind(
                &raw mut (*std_unique_lock_std_mutex_::mutex(LvalueRef::bind(&raw const (*lock)))),
            )),
            (&raw mut end as *mut ::libc::timespec).cast_const(),
        );
        return if {
            temporary!(__tmp_81: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            libcc2rs::is_lt({
                temporary!(__tmp_81 = std_chrono_steady_clock::now());
                operator_cmp_24(LvalueRef::bind(&mut __tmp_81), LvalueRef::bind(time))
            })
        } {
            std_cv_status_no_timeout
        } else {
            std_cv_status_timeout
        };
    }
}
impl Destructible for std_condition_variable {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        libc::pthread_cond_destroy(&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_barrier__lambda_at_std_future_cpp_68_21___arrival_token {
    phase_: usize,
}
impl std_barrier__lambda_at_std_future_cpp_68_21___arrival_token {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: RvalueRef<std_barrier__lambda_at_std_future_cpp_68_21___arrival_token>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_barrier__lambda_at_std_future_cpp_68_21___arrival_token;
        (&raw mut (*this).phase_).write((*_a0).phase_);
    }
}
impl Default for std_barrier__lambda_at_std_future_cpp_68_21___arrival_token {
    fn default() -> Self {
        unsafe { std_barrier__lambda_at_std_future_cpp_68_21___arrival_token { phase_: 0_usize } }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_barrier__lambda_at_std_future_cpp_68_21__ {
    mutex_: std_mutex,
    cond_: std_condition_variable,
    completion_: FnPtr<fn()>,
    expected_: isize,
    left_: isize,
    phase_: usize,
}
impl std_barrier__lambda_at_std_future_cpp_68_21__ {
    pub unsafe fn constructor_1(this: *mut Self, mut expected: isize, mut completion: FnPtr<fn()>) {
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
            }
        });
        std_condition_variable::constructor_1(&raw mut (*this).cond_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cond_));
            }
        });
        (&raw mut (*this).completion_).write(completion.move_from());
        (&raw mut (*this).expected_).write(expected);
        (&raw mut (*this).left_).write(expected);
        (&raw mut (*this).phase_).write(0_usize);
    }
    pub unsafe fn arrive_and_wait(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_barrier__lambda_at_std_future_cpp_68_21__;
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).mutex_))
        );
        let phase: usize = (*this).phase_;
        std_barrier__lambda_at_std_future_cpp_68_21__::arrive_locked(
            LvalueRef::bind(this),
            1_isize,
        );
        'loop_: while ((*this).phase_) == (phase) {
            std_condition_variable::wait(
                LvalueRef::bind(&raw mut (*this).cond_),
                LvalueRef::bind(&mut lock),
            );
        }
    }
    unsafe fn arrive_locked(this: LvalueRef<Self>, mut n: isize) {
        let this = this.as_ptr() as *mut std_barrier__lambda_at_std_future_cpp_68_21__;
        (*this).left_ -= n;
        if ((*this).left_) == (0_isize) {
            (*this).completion_.call();
            (*this).left_ = (*this).expected_;
            (*this).phase_.prefix_inc();
            std_condition_variable::notify_all(LvalueRef::bind(&raw mut (*this).cond_));
        }
    }
}
impl std_jthread {
    pub unsafe fn constructor_2_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        std_stop_source::constructor_1(&raw mut (*this).stop_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stop_));
            }
        });
        std_jthread::start_18_class__lambda_at_std_future_cpp_58_21_(
            &raw mut (*this).thread_,
            LvalueRef::bind(&mut (*this).stop_),
            RvalueRef::bind(f),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
            }
        });
    }
}
impl std_jthread {
    pub unsafe fn constructor_2_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        std_stop_source::constructor_1(&raw mut (*this).stop_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stop_));
            }
        });
        std_jthread::start_18_class__lambda_at_std_future_cpp_72_22_(
            &raw mut (*this).thread_,
            LvalueRef::bind(&mut (*this).stop_),
            RvalueRef::bind(f),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
            }
        });
    }
}
impl std_jthread {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        f: RvalueRef<FnPtr<fn(ParameterObject<std_stop_token>)>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(ParameterObject<std_stop_token>)>;
        std_stop_source::constructor_1(&raw mut (*this).stop_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stop_));
            }
        });
        std_jthread::start_18_class__lambda_at_std_future_cpp_86_20_(
            &raw mut (*this).thread_,
            LvalueRef::bind(&mut (*this).stop_),
            RvalueRef::bind(f),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_jthread {
    stop_: std_stop_source,
    thread_: std_thread,
}
impl std_jthread {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_stop_source::constructor_2(
            &raw mut (*this).stop_,
            *libcc2rs::LazyStatic::get(&raw mut nostopstate_111),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stop_));
            }
        });
        (&raw mut (*this).thread_).write(<std_thread>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_jthread>) {
        let _a0 = _a0.as_ptr() as *mut std_jthread;
        std_stop_source::constructor_4(&raw mut (*this).stop_, RvalueRef::bind(&mut (*_a0).stop_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stop_));
            }
        });
        std_thread::constructor_4(
            &raw mut (*this).thread_,
            RvalueRef::bind(&mut (*_a0).thread_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
            }
        });
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_jthread>) {
        let this = this.as_ptr() as *mut std_jthread;
        let other = other.as_ptr() as *mut std_jthread;
        {
            let _other: *mut std_stop_source = &mut (*other).stop_;
            std_stop_source::swap(
                LvalueRef::bind(&raw mut (*this).stop_),
                LvalueRef::bind(_other),
            )
        };
        {
            let _other: *mut std_thread = &mut (*other).thread_;
            std_thread::swap(
                LvalueRef::bind(&raw mut (*this).thread_),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_jthread;
        return std_thread::joinable(LvalueRef::bind(&raw const (*this).thread_));
    }
    pub unsafe fn join(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_jthread;
        std_thread::join(LvalueRef::bind(&raw mut (*this).thread_));
    }
    pub unsafe fn detach(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_jthread;
        std_thread::detach(LvalueRef::bind(&raw mut (*this).thread_));
    }
    pub unsafe fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.as_ptr() as *const std_jthread;
        return std_thread::get_id(LvalueRef::bind(&raw const (*this).thread_));
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr() as *mut std_jthread;
        return std_thread::native_handle(LvalueRef::bind(&raw mut (*this).thread_));
    }
    pub unsafe fn get_stop_source(this: LvalueRef<Self>, __return: *mut std_stop_source) {
        let this = this.as_ptr() as *mut std_jthread;
        std_stop_source::constructor_3(__return, LvalueRef::bind(&(*this).stop_));
        return;
    }
    pub unsafe fn get_stop_token(this: LvalueRef<Const<Self>>, __return: *mut std_stop_token) {
        let this = this.as_ptr() as *const std_jthread;
        std_stop_source::get_token(LvalueRef::bind(&raw const (*this).stop_), __return);
        return;
    }
    pub unsafe fn request_stop(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std_jthread;
        return std_stop_source::request_stop(LvalueRef::bind(&raw mut (*this).stop_));
    }
    pub unsafe fn hardware_concurrency() -> u32 {
        return std_thread::hardware_concurrency();
    }
    unsafe fn stop(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_jthread;
        if std_jthread::joinable(LvalueRef::bind((this).cast_const())) {
            std_jthread::request_stop(LvalueRef::bind(this));
            std_jthread::join(LvalueRef::bind(this));
        }
    }
    unsafe fn start_18_class__lambda_at_std_future_cpp_58_21_(
        __return: *mut std_thread,
        stop: LvalueRef<std_stop_source>,
        f: RvalueRef<FnPtr<fn()>>,
    ) {
        let stop = stop.as_ptr() as *mut std_stop_source;
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        {
            std_thread::constructor_2_6(__return, RvalueRef::bind(f));
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn start_18_class__lambda_at_std_future_cpp_72_22_(
        __return: *mut std_thread,
        stop: LvalueRef<std_stop_source>,
        f: RvalueRef<FnPtr<fn()>>,
    ) {
        let stop = stop.as_ptr() as *mut std_stop_source;
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        {
            std_thread::constructor_2_7(__return, RvalueRef::bind(f));
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn start_18_class__lambda_at_std_future_cpp_86_20_(
        __return: *mut std_thread,
        stop: LvalueRef<std_stop_source>,
        f: RvalueRef<FnPtr<fn(ParameterObject<std_stop_token>)>>,
    ) {
        let stop = stop.as_ptr() as *mut std_stop_source;
        let f = f.as_ptr() as *mut FnPtr<fn(ParameterObject<std_stop_token>)>;
        {
            {
                temporary!(__tmp_82: std_stop_token = ZeroInitialization::zero_init());
                std_thread::constructor_2_8(
                    __return,
                    RvalueRef::bind(f),
                    RvalueRef::bind(temporary!(
                        __tmp_82,
                        std_stop_source::get_token(
                            LvalueRef::bind(&raw const (*stop)),
                            &raw mut __tmp_82,
                        )
                    )),
                )
            };
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Destructible for std_jthread {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_jthread;
        std_jthread::stop(LvalueRef::bind(this));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stop_));
    }
}
impl MoveAssignable for std_jthread {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_jthread>,
    ) -> LvalueRef<std_jthread> {
        let this = this.as_ptr() as *mut std_jthread;
        let other = other.as_ptr() as *mut std_jthread;
        {
            temporary!(__tmp_83: std_jthread = ZeroInitialization::zero_init());
            std_jthread::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_83,
                        std_jthread::constructor_4(&raw mut __tmp_83, RvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub type std_future_errc = i32;
pub const std_future_errc_future_already_retrieved: std_future_errc = 1;
pub const std_future_errc_promise_already_satisfied: std_future_errc = 2;
pub const std_future_errc_no_state: std_future_errc = 3;
pub const std_future_errc_broken_promise: std_future_errc = 4;
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_future_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_category>(c"St26__cpp2rust_future_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_future_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_future_category,
                __base
            )
                as *const std___cpp2rust_future_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_future_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_future_category,
                    __base
                ) as *const std___cpp2rust_future_category),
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
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_future_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_future_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_future_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_future_category;
        return c"future".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_future_category;
        'switch: {
            match { (code) as std_future_errc } {
                __v if __v == std_future_errc_broken_promise => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"Broken promise".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"Broken promise".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_future_already_retrieved => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"Future already retrieved".as_ptr(),
                            (0..)
                                .take_while(|&i| {
                                    *(c"Future already retrieved".as_ptr()).add(i) != 0
                                })
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_promise_already_satisfied => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"Promise already satisfied".as_ptr(),
                            (0..)
                                .take_while(|&i| {
                                    *(c"Promise already satisfied".as_ptr()).add(i) != 0
                                })
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_no_state => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"No associated state".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"No associated state".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                _ => {}
            }
        };
        __return.write(
            std::slice::from_raw_parts(
                c"Unknown error".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"Unknown error".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_category::__VTABLE_0));
    }
}
pub unsafe fn future_category_112() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_113);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_113)).__base);
}
pub unsafe fn make_error_code_82(mut e: std_future_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            e as i32,
            LvalueRef::bind((future_category_112()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_future_error {
    pub __base: std_logic_error,
    code_: std_error_code,
}
impl std_future_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_future_error>(c"St12future_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_future_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
}
impl std_future_error {
    unsafe fn delete_virtual(__p: *mut std_future_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_future_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_future_error>) {
        let __p = this.as_ptr() as *mut std_future_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_future_error {
    pub unsafe fn constructor_1(this: *mut Self, mut e: std_future_errc) {
        {
            temporary!(__tmp_86: std_error_code = ZeroInitialization::zero_init());
            temporary!(__tmp_85: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_84: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_logic_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_84 = {
                        let mut __s = ::std::slice::from_raw_parts(
                            c"std::future_error: ".as_ptr(),
                            libc::strlen(c"std::future_error: ".as_ptr()),
                        )
                        .to_vec();
                        __s.extend_from_slice(
                            &(*temporary!(
                                __tmp_85,
                                std_error_code::message(
                                    LvalueRef::bind(
                                        &(*(temporary!(__tmp_86 = make_error_code_82(e,))))
                                    ),
                                    &raw mut __tmp_85,
                                )
                            )),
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write(make_error_code_82(e));
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_future_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_future_error>>) {
        let _a0 = _a0.as_ptr() as *const std_future_error;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_future_error>) {
        let _a0 = _a0.as_ptr() as *mut std_future_error;
        std_logic_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
pub type std_future_status = i32;
pub const std_future_status_ready: std_future_status = 0;
pub const std_future_status_timeout: std_future_status = 1;
pub const std_future_status_deferred: std_future_status = 2;
pub type std_launch = i32;
pub const std_launch_async: std_launch = 1;
pub const std_launch_deferred: std_launch = 2;
pub unsafe fn operator_bitand_114(mut a: std_launch, mut b: std_launch) -> std_launch {
    return ((a as i32) & (b as i32)) as std_launch;
}
pub unsafe fn operator_bitor_115(mut a: std_launch, mut b: std_launch) -> std_launch {
    return ((a as i32) | (b as i32)) as std_launch;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_future_void_ {
    pub __base: std___cpp2rust_future_void_,
}
impl std_future_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let state = state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        {
            temporary!(__tmp_87: std_shared_ptr_std___cpp2rust_future_state_void__ = ZeroInitialization::zero_init());
            std___cpp2rust_future_void_::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_87,
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(
                        &raw mut __tmp_87,
                        RvalueRef::bind(state)
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_future_void_>) {
        let _a0 = _a0.as_ptr() as *mut std_future_void_;
        std___cpp2rust_future_void_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn get(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_future_void_;
        std___cpp2rust_future_void_::state(LvalueRef::bind(&raw const (*this).__base));
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(RvalueRef::bind(
                &mut (*this).__base.state_
            ))
        );
        std___cpp2rust_future_state_void_::get(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                LvalueRef::bind(&raw const state),
            )),
        ));
    }
}
impl MoveAssignable for std_future_void_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_future_void_>,
    ) -> LvalueRef<std_future_void_> {
        let this = this.as_ptr() as *mut std_future_void_;
        let other = other.as_ptr() as *mut std_future_void_;
        {
            let _other: *mut std_shared_ptr_std___cpp2rust_future_state_void__ =
                &mut (*other).__base.state_;
            assign!((*this).__base.state_ = RvalueRef(*_other))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_future_void_ {
    fn default() -> Self {
        unsafe {
            std_future_void_ {
                __base: <std___cpp2rust_future_void_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_future_int_ {
    pub __base: std___cpp2rust_future_int_,
}
impl std_future_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let state = state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        {
            temporary!(__tmp_88: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std___cpp2rust_future_int_::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_88,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                        &raw mut __tmp_88,
                        RvalueRef::bind(state)
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_future_int_>) {
        let _a0 = _a0.as_ptr() as *mut std_future_int_;
        std___cpp2rust_future_int_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_future_int_;
        std___cpp2rust_future_int_::state(LvalueRef::bind(&raw const (*this).__base));
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(RvalueRef::bind(
                &mut (*this).__base.state_
            ))
        );
        return *((std___cpp2rust_future_state_int_::get(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                LvalueRef::bind(&raw const state),
            )),
        )))
        .as_ptr() as *mut i32);
    }
}
impl MoveAssignable for std_future_int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_future_int_>,
    ) -> LvalueRef<std_future_int_> {
        let this = this.as_ptr() as *mut std_future_int_;
        let other = other.as_ptr() as *mut std_future_int_;
        {
            let _other: *mut std_shared_ptr_std___cpp2rust_future_state_int__ =
                &mut (*other).__base.state_;
            assign!((*this).__base.state_ = RvalueRef(*_other))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_future_int_ {
    fn default() -> Self {
        unsafe {
            std_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub __base:
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    ) {
        let state =  state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
        {
            temporary!(__tmp_89: std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());
            std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_89, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(&raw mut __tmp_89, RvalueRef::bind(state )) )) )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn get(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *mut std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::state ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ;
        object!(state, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(RvalueRef::bind(& mut ( * this ) . __base . state_ )));
        __return .write ( std::mem::replace( &mut ( * ((std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_arrow ( LvalueRef::bind(&raw const state ) , ) ) ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  , vec![0]) ) ;
        return;
    }
}
impl Default for std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn default() -> Self {
        unsafe {
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { __base : <std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_future_long_ {
    pub __base: std___cpp2rust_future_long_,
}
impl std_future_long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_long__>,
    ) {
        let state = state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        {
            temporary!(__tmp_90: std_shared_ptr_std___cpp2rust_future_state_long__ = ZeroInitialization::zero_init());
            std___cpp2rust_future_long_::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_90,
                    std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(
                        &raw mut __tmp_90,
                        RvalueRef::bind(state)
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_future_long_>) {
        let _a0 = _a0.as_ptr() as *mut std_future_long_;
        std___cpp2rust_future_long_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> i64 {
        let this = this.as_ptr() as *mut std_future_long_;
        std___cpp2rust_future_long_::state(LvalueRef::bind(&raw const (*this).__base));
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(RvalueRef::bind(
                &mut (*this).__base.state_
            ))
        );
        return *((std___cpp2rust_future_state_long_::get(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_long__::operator_arrow(
                LvalueRef::bind(&raw const state),
            )),
        )))
        .as_ptr() as *mut i64);
    }
}
impl Default for std_future_long_ {
    fn default() -> Self {
        unsafe {
            std_future_long_ {
                __base: <std___cpp2rust_future_long_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_future_int_ref_ {
    pub __base: std___cpp2rust_future_int_ref_,
}
impl std_future_int_ref_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int_ref__>,
    ) {
        let state = state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        {
            temporary!(__tmp_91: std_shared_ptr_std___cpp2rust_future_state_int_ref__ = ZeroInitialization::zero_init());
            std___cpp2rust_future_int_ref_::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_91,
                    std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_12(
                        &raw mut __tmp_91,
                        RvalueRef::bind(state)
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_future_int_ref_>) {
        let _a0 = _a0.as_ptr() as *mut std_future_int_ref_;
        std___cpp2rust_future_int_ref_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_future_int_ref_;
        std___cpp2rust_future_int_ref_::state(LvalueRef::bind(&raw const (*this).__base));
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_12(RvalueRef::bind(
                &mut (*this).__base.state_
            ))
        );
        return LvalueRef::bind(
            (std___cpp2rust_future_state_int_ref_::get(LvalueRef::bind(
                &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int_ref__::operator_arrow(
                    LvalueRef::bind(&raw const state),
                )),
            )))
            .as_ptr() as *mut i32,
        );
    }
}
impl Default for std_future_int_ref_ {
    fn default() -> Self {
        unsafe {
            std_future_int_ref_ {
                __base: <std___cpp2rust_future_int_ref_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_shared_future_void_ {
    pub __base: std___cpp2rust_future_void_,
}
impl std_shared_future_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, other: RvalueRef<std_future_void_>) {
        let other = other.as_ptr() as *mut std_future_void_;
        {
            temporary!(__tmp_92: std_shared_ptr_std___cpp2rust_future_state_void__ = ZeroInitialization::zero_init());
            std___cpp2rust_future_void_::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_92,
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(
                        &raw mut __tmp_92,
                        RvalueRef::bind(&mut (*other).__base.state_)
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_shared_future_void_;
        std___cpp2rust_future_state_void_::get(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_future_void_::state(LvalueRef::bind(
                &raw const (*this).__base,
            )))
            .as_ptr() as *mut std___cpp2rust_future_state_void_)),
        ));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_shared_future_void_>>) {
        let _a0 = _a0.as_ptr() as *const std_shared_future_void_;
        std___cpp2rust_future_void_::constructor_4(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_shared_future_void_>) {
        let _a0 = _a0.as_ptr() as *mut std_shared_future_void_;
        std___cpp2rust_future_void_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Default for std_shared_future_void_ {
    fn default() -> Self {
        unsafe {
            std_shared_future_void_ {
                __base: <std___cpp2rust_future_void_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_shared_future_int_ {
    pub __base: std___cpp2rust_future_int_,
}
impl std_shared_future_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_shared_future_int_>>) {
        let _a0 = _a0.as_ptr() as *const std_shared_future_int_;
        std___cpp2rust_future_int_::constructor_4(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_shared_future_int_>) {
        let _a0 = _a0.as_ptr() as *mut std_shared_future_int_;
        std___cpp2rust_future_int_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Default for std_shared_future_int_ {
    fn default() -> Self {
        unsafe {
            std_shared_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub __base:
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 =  _a0.as_ptr() as *const std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Default
    for std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn default() -> Self {
        unsafe {
            std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { __base : <std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_shared_future_long_ {
    pub __base: std___cpp2rust_future_long_,
}
impl std_shared_future_long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_shared_future_long_>>) {
        let _a0 = _a0.as_ptr() as *const std_shared_future_long_;
        std___cpp2rust_future_long_::constructor_4(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_shared_future_long_>) {
        let _a0 = _a0.as_ptr() as *mut std_shared_future_long_;
        std___cpp2rust_future_long_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Default for std_shared_future_long_ {
    fn default() -> Self {
        unsafe {
            std_shared_future_long_ {
                __base: <std___cpp2rust_future_long_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_shared_future_int_ref_ {
    pub __base: std___cpp2rust_future_int_ref_,
}
impl std_shared_future_int_ref_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std_shared_future_int_ref_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_shared_future_int_ref_;
        std___cpp2rust_future_int_ref_::constructor_4(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_shared_future_int_ref_>) {
        let _a0 = _a0.as_ptr() as *mut std_shared_future_int_ref_;
        std___cpp2rust_future_int_ref_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Default for std_shared_future_int_ref_ {
    fn default() -> Self {
        unsafe {
            std_shared_future_int_ref_ {
                __base: <std___cpp2rust_future_int_ref_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_promise_void_ {
    pub __base: std___cpp2rust_promise_void_,
}
impl std_promise_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_promise_void_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_promise_void_>) {
        let _a0 = _a0.as_ptr() as *mut std_promise_void_;
        std___cpp2rust_promise_void_::constructor_2(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_promise_void_>) {
        let this = this.as_ptr() as *mut std_promise_void_;
        let other = other.as_ptr() as *mut std_promise_void_;
        {
            let _other: *mut std_shared_ptr_std___cpp2rust_future_state_void__ =
                &mut (*other).__base.state_;
            std_shared_ptr_std___cpp2rust_future_state_void__::swap(
                LvalueRef::bind(&raw mut (*this).__base.state_),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn set_value(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_promise_void_;
        std___cpp2rust_future_state_void_::set(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_promise_void_::state(LvalueRef::bind(
                &raw mut (*this).__base,
            )))
            .as_ptr() as *mut std___cpp2rust_future_state_void_)),
        ));
        std___cpp2rust_future_base::finish(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                LvalueRef::bind(&raw const (*this).__base.state_),
            ))
            .__base,
        ));
    }
    pub unsafe fn set_value_at_thread_exit(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_promise_void_;
        std___cpp2rust_future_state_void_::set(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_promise_void_::state(LvalueRef::bind(
                &raw mut (*this).__base,
            )))
            .as_ptr() as *mut std___cpp2rust_future_state_void_)),
        ));
        std___cpp2rust_promise_void_::finish_at_thread_exit(LvalueRef::bind(
            &raw mut (*this).__base,
        ));
    }
}
impl MoveAssignable for std_promise_void_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_promise_void_>,
    ) -> LvalueRef<std_promise_void_> {
        let this = this.as_ptr() as *mut std_promise_void_;
        let other = other.as_ptr() as *mut std_promise_void_;
        {
            temporary!(__tmp_93: std_promise_void_ = ZeroInitialization::zero_init());
            std_promise_void_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_93,
                        std_promise_void_::constructor_2(&raw mut __tmp_93, RvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_promise_int_ {
    pub __base: std___cpp2rust_promise_int_,
}
impl std_promise_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_promise_int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_promise_int_>) {
        let _a0 = _a0.as_ptr() as *mut std_promise_int_;
        std___cpp2rust_promise_int_::constructor_2(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn set_value_8(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_promise_int_;
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_future_state_int_::set_1_int(
            LvalueRef::bind(
                &raw mut (*((std___cpp2rust_promise_int_::state(LvalueRef::bind(
                    &raw mut (*this).__base,
                )))
                .as_ptr() as *mut std___cpp2rust_future_state_int_)),
            ),
            RvalueRef::bind(value),
        );
        std___cpp2rust_future_base::finish(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                LvalueRef::bind(&raw const (*this).__base.state_),
            ))
            .__base,
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_promise_int_ref_ {
    pub __base: std___cpp2rust_promise_int_ref_,
}
impl std_promise_int_ref_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_promise_int_ref_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_promise_int_ref_>) {
        let _a0 = _a0.as_ptr() as *mut std_promise_int_ref_;
        std___cpp2rust_promise_int_ref_::constructor_2(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn set_value(this: LvalueRef<Self>, value: LvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_promise_int_ref_;
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_future_state_int_ref_::set(
            LvalueRef::bind(
                &raw mut (*((std___cpp2rust_promise_int_ref_::state(LvalueRef::bind(
                    &raw mut (*this).__base,
                )))
                .as_ptr()
                    as *mut std___cpp2rust_future_state_int_ref_)),
            ),
            LvalueRef::bind(value),
        );
        std___cpp2rust_future_base::finish(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int_ref__::operator_arrow(
                LvalueRef::bind(&raw const (*this).__base.state_),
            ))
            .__base,
        ));
    }
}
impl std_packaged_task_int__int__int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>;
        make_shared_90(&raw mut (*this).state_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___::constructor_3_2(&raw mut (*this).task_,  base_ptr!({ let __p: *mut std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_  = Box::leak(Box::new(<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ >::zero_init())); std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_task_int__int__int_   ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_packaged_task_int__int__int__ { state_ : std_shared_ptr_std___cpp2rust_future_state_int__ , task_ : std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ , }
impl std_packaged_task_int__int__int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).state_)
            .write(<std_shared_ptr_std___cpp2rust_future_state_int__>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___::construct_1(&raw mut (*this).task_) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_packaged_task_int__int__int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_packaged_task_int__int__int__;
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___::constructor_6(&raw mut (*this).task_, RvalueRef::bind(& mut ( * _a0 ) . task_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
            }
        });
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_packaged_task_int__int__int__>) {
        let this = this.as_ptr() as *mut std_packaged_task_int__int__int__;
        let other = other.as_ptr() as *mut std_packaged_task_int__int__int__;
        {
            let _other: *mut std_shared_ptr_std___cpp2rust_future_state_int__ =
                &mut (*other).state_;
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(&raw mut (*this).state_),
                LvalueRef::bind(_other),
            )
        };
        {
            let _other: *mut std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___  = & mut ( * other ) . task_ ;
            std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___::swap ( LvalueRef::bind(&raw mut ( * this ) . task_ ) , LvalueRef ::bind ( _other ) , )
        };
    }
    pub unsafe fn get_future(this: LvalueRef<Self>, __return: *mut std_future_int_) {
        let this = this.as_ptr() as *mut std_packaged_task_int__int__int__;
        std_packaged_task_int__int__int__::check(LvalueRef::bind((this).cast_const()));
        std___cpp2rust_future_base::retrieve(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .__base,
        ));
        {
            temporary!(__tmp_94: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_future_int_::constructor_2(
                __return,
                ParameterObject::bind(temporary!(
                    __tmp_94,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                        &raw mut __tmp_94,
                        LvalueRef::bind(&(*this).state_)
                    )
                )),
            )
        };
        return;
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>, mut args_0: i32, mut args_1: i32) {
        let this = this.as_ptr() as *mut std_packaged_task_int__int__int__;
        std_packaged_task_int__int__int__::check(LvalueRef::bind((this).cast_const()));
        std___cpp2rust_future_base::check_unclaimed(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .__base,
        ));
        {
            let __object = &raw mut ( * std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . task_ ) , ) ) ;
            let _state: *mut std___cpp2rust_future_state_int_ =
                &mut (*((std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(
                    LvalueRef::bind(&raw const (*this).state_),
                ))
                .as_ptr() as *mut std___cpp2rust_future_state_int_));
            let _args_1: i32 = args_0;
            let _args_2: i32 = args_1;
            std___cpp2rust_task_int__int__int_::run_virtual(
                LvalueRef::bind(__object),
                LvalueRef::bind(_state),
                _args_1,
                _args_2,
            )
        };
        std___cpp2rust_future_base::finish(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .__base,
        ));
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_packaged_task_int__int__int__;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_96(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
    }
}
impl Destructible for std_packaged_task_int__int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_packaged_task_int__int__int__;
        if !({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_96(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            std___cpp2rust_future_base::abandon(LvalueRef::bind(
                &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                    LvalueRef::bind(&raw const (*this).state_),
                ))
                .__base,
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
    }
}
impl MoveAssignable for std_packaged_task_int__int__int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_packaged_task_int__int__int__>,
    ) -> LvalueRef<std_packaged_task_int__int__int__> {
        let this = this.as_ptr() as *mut std_packaged_task_int__int__int__;
        let other = other.as_ptr() as *mut std_packaged_task_int__int__int__;
        {
            temporary!(__tmp_95: std_packaged_task_int__int__int__ = ZeroInitialization::zero_init());
            std_packaged_task_int__int__int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_95,
                        std_packaged_task_int__int__int__::constructor_4(
                            &raw mut __tmp_95,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_future_base {
    pub __vptr: VPtr<std___cpp2rust_future_base_VTable>,
    mutex_: std_mutex,
    cond_: std_condition_variable,
    exception_: ExceptionPtr,
    claimed_: bool,
    ready_: bool,
    retrieved_: bool,
}
pub struct std___cpp2rust_future_base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_future_base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_future_base),
    pub __destroy: unsafe fn(*mut std___cpp2rust_future_base),
    pub is_deferred: unsafe fn(LvalueRef<Const<std___cpp2rust_future_base>>) -> bool,
    pub complete: unsafe fn(LvalueRef<std___cpp2rust_future_base>),
}
impl std___cpp2rust_future_base {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_base>(c"St22__cpp2rust_future_base"),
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
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
    pub unsafe fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_future_base>>) -> bool {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_future_base))
            .__vptr
            .get()
            .is_deferred;
        __f(this)
    }
    pub unsafe fn complete_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_future_base))
            .__vptr
            .get()
            .complete;
        __f(this)
    }
}
impl std___cpp2rust_future_base {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_base) {
        let __p = __p as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_base;
        let __p = __p as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
            }
        });
        std_condition_variable::constructor_1(&raw mut (*this).cond_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cond_));
            }
        });
        (&raw mut (*this).exception_).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
            }
        });
        (&raw mut (*this).claimed_).write(false);
        (&raw mut (*this).ready_).write(false);
        (&raw mut (*this).retrieved_).write(false);
    }
    pub unsafe fn is_deferred(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_future_base;
        return false;
    }
    pub unsafe fn complete(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
    }
    pub unsafe fn wait(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        std___cpp2rust_future_base::complete_virtual(LvalueRef::bind(this));
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).mutex_))
        );
        'loop_: while !((*this).ready_) {
            std_condition_variable::wait(
                LvalueRef::bind(&raw mut (*this).cond_),
                LvalueRef::bind(&mut lock),
            );
        }
    }
    pub unsafe fn claim(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).claimed_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_promise_already_satisfied);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        (*this).claimed_ = true;
    }
    pub unsafe fn check_unclaimed(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).claimed_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_promise_already_satisfied);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
    }
    pub unsafe fn unclaim(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).claimed_ = false;
    }
    pub unsafe fn finish(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).ready_ = true;
        std_condition_variable::notify_all(LvalueRef::bind(&raw mut (*this).cond_));
    }
    pub unsafe fn set_exception(this: LvalueRef<Self>, mut exception: ExceptionPtr) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        std___cpp2rust_future_base::claim(LvalueRef::bind(this));
        {
            (*this).exception_ = ::std::mem::take(&mut exception);
        };
    }
    pub unsafe fn abandon(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        {
            object!(
                lock,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
            );
            if (*this).claimed_ {
                return;
            }
            (*this).claimed_ = true;
        }
        {
            temporary!(__tmp_97: std_future_error = ZeroInitialization::zero_init());
            temporary!(__tmp_96: ExceptionPtr = ZeroInitialization::zero_init());
            {
                (*this).exception_ = ::std::mem::take(
                    &mut (*(temporary!(
                        __tmp_96 = {
                            temporary!(
                                __tmp_97,
                                std_future_error::constructor_1(
                                    &raw mut __tmp_97,
                                    std_future_errc_broken_promise
                                )
                            );
                            make_exception_ptr_116(ParameterObject::bind(&mut __tmp_97))
                        }
                    ))),
                );
            }
        };
        std___cpp2rust_future_base::finish(LvalueRef::bind(this));
    }
    pub unsafe fn retrieve(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).retrieved_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_future_already_retrieved);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        (*this).retrieved_ = true;
    }
    pub unsafe fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std___cpp2rust_future_base;
        if {
            temporary!(__tmp_98: ExceptionPtr = ZeroInitialization::zero_init());
            !(((*this).exception_) == (*temporary!(__tmp_98 = ExceptionPtr::default())))
        } {
            libcc2rs::rethrow_exception((*this).exception_.clone());
        }
    }
    pub unsafe fn wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_future_status {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        if std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind((this).cast_const())) {
            return std_future_status_deferred;
        }
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).mutex_))
        );
        'loop_: while !((*this).ready_) {
            if {
                temporary!(__tmp_99: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
                ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_99 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * time ) ) , ) ) ) ) ) , ) ) <= ( 0_i64 )
            } {
                std_unique_lock_std_mutex_::unlock(LvalueRef::bind(&raw mut lock));
                libc::sched_yield();
                return std_future_status_timeout;
            }
            if (   ( std_condition_variable::wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(&raw mut ( * this ) . cond_ ) , LvalueRef ::bind ( & mut lock ) , LvalueRef ::bind ( time ) , ) ) == ( std_cv_status_timeout )   ) && ( ! ( ( * this ) . ready_ ) ) { return std_future_status_timeout ;
}
        }
        return std_future_status_ready;
    }
}
impl Destructible for std___cpp2rust_future_base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cond_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_state_void_ {
    pub __base: std___cpp2rust_future_base,
}
impl std___cpp2rust_future_state_void_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_void_>(
            c"St23__cpp2rust_future_stateIvE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_void_, __base)
                as *mut std___cpp2rust_future_state_void_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_void_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_void_, __base)
                as *mut std___cpp2rust_future_state_void_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_void_, __base)
                as *mut std___cpp2rust_future_state_void_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
}
impl std___cpp2rust_future_state_void_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_state_void_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_void_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_void_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_state_void_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_void_ {
    pub unsafe fn set(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_void_;
        std___cpp2rust_future_base::claim(LvalueRef::bind(&raw mut (*this).__base));
    }
    pub unsafe fn get(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_void_;
        std___cpp2rust_future_base::wait(LvalueRef::bind(&raw mut (*this).__base));
        std___cpp2rust_future_base::rethrow(LvalueRef::bind(&raw const (*this).__base));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_future_base::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_void_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_future_state_int_ {
    pub __base: std___cpp2rust_future_base,
    value_: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_future_state_int_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_int_>(c"St23__cpp2rust_future_stateIiE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_int_, __base)
                as *mut std___cpp2rust_future_state_int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_int_, __base)
                as *mut std___cpp2rust_future_state_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_int_, __base)
                as *mut std___cpp2rust_future_state_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
}
impl std___cpp2rust_future_state_int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_state_int_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_state_int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_int_;
        std___cpp2rust_future_base::wait(LvalueRef::bind(&raw mut (*this).__base));
        std___cpp2rust_future_base::rethrow(LvalueRef::bind(&raw const (*this).__base));
        return LvalueRef::bind(
            &mut (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                &raw const (*this).value_,
            )))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_future_base::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_int_::__VTABLE_0));
        std_unique_ptr_int__std_default_delete_int__::construct(&raw mut (*this).value_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value_));
            }
        });
    }
    pub unsafe fn set_1_int(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_int_;
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_future_base::claim(LvalueRef::bind(&raw mut (*this).__base));
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            std_unique_ptr_int__std_default_delete_int__::reset(
                LvalueRef::bind(&raw mut (*this).value_),
                Box::leak(Box::new(*value)) as *mut i32,
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___cpp2rust_future_base::unclaim(LvalueRef::bind(&raw mut (*this).__base));
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
    pub unsafe fn set_result_2_class_std___cpp2rust_async_call_int__int__ptr__int___int__ref(
        this: LvalueRef<Self>,
        f: LvalueRef<std___cpp2rust_async_call_int__int__ptr__int___int_>,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_int_;
        let f = f.as_ptr() as *mut std___cpp2rust_async_call_int__int__ptr__int___int_;
        {
            temporary!(__tmp_100: i32 = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_100 = std___cpp2rust_async_call_int__int__ptr__int___int_::operator_call(
                        LvalueRef::bind(&raw mut (*f)),
                    )
                );
                std___cpp2rust_future_state_int_::set_1_int(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_100),
                )
            }
        };
    }
    pub unsafe fn set_result_2_class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23___ref(
        this: LvalueRef<Self>,
        f: LvalueRef<std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__>,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_int_;
        let f = f.as_ptr() as *mut std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__;
        {
            temporary!(__tmp_101: i32 = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(__tmp_101 = std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__ :: operator_call ( LvalueRef::bind(&raw mut ( * f ) ) , ) );
                std___cpp2rust_future_state_int_::set_1_int(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_101),
                )
            }
        };
    }
    pub unsafe fn set_result_2_class__lambda_at_future_492_34__ref(
        this: LvalueRef<Self>,
        f: LvalueRef<FnPtr<fn() -> i32>>,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_int_;
        let f = f.as_ptr() as *mut FnPtr<fn() -> i32>;
        {
            temporary!(__tmp_102: i32 = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(__tmp_102 = (*f).call());
                std___cpp2rust_future_state_int_::set_1_int(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_102),
                )
            }
        };
    }
}
impl Destructible for std___cpp2rust_future_state_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_int_;
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_int_::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std___cpp2rust_future_base , value_ : std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St23__cpp2rust_future_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_future_base::is_deferred(LvalueRef::bind( __this.as_ptr() as *const std___cpp2rust_future_base  ), ) },complete: |__this, | unsafe { std___cpp2rust_future_base::complete(LvalueRef::bind( __this.as_ptr() as *mut std___cpp2rust_future_base  ), ) },};
}
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let __p =  this.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std___cpp2rust_future_base::wait(LvalueRef::bind(&raw mut (*this).__base));
        std___cpp2rust_future_base::rethrow(LvalueRef::bind(&raw const (*this).__base));
        return LvalueRef ::bind ( & mut ( * ((std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . value_ ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_future_base::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____::construct(&raw mut (*this).value_) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value_));
            }
        });
    }
    pub unsafe fn set_1_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        value: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *mut Vec<libc::c_char>;
        std___cpp2rust_future_base::claim(LvalueRef::bind(&raw mut (*this).__base));
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____::reset ( LvalueRef::bind(&raw mut ( * this ) . value_ ) ,  Box::leak(Box::new(std::mem::replace( &mut ( * value )  , vec![0]) )) as *mut Vec<libc::c_char>   , ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___cpp2rust_future_base::unclaim(LvalueRef::bind(&raw mut (*this).__base));
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
    pub unsafe fn set_result_2_class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr__ref(
        this: LvalueRef<Self>,
        f: LvalueRef<std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ >,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let f =  f.as_ptr() as *mut std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_  ;
        {
            temporary!(__tmp_103: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(__tmp_103, std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ :: operator_call ( LvalueRef::bind(&raw mut ( * f ) ) , &raw mut __tmp_103 , ) );
                std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::set_1_class_std_basic_string_char_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_103 ) , )
            }
        };
    }
}
impl Destructible for std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value_));
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
} unsafe fn delete_object(this: *mut Self) { Self::delete_virtual(this) } }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_future_state_long_ {
    pub __base: std___cpp2rust_future_base,
    value_: std_unique_ptr_long__std_default_delete_long__,
}
impl std___cpp2rust_future_state_long_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_long_>(
            c"St23__cpp2rust_future_stateIlE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_long_, __base)
                as *mut std___cpp2rust_future_state_long_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_long_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_long_, __base)
                as *mut std___cpp2rust_future_state_long_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_long_, __base)
                as *mut std___cpp2rust_future_state_long_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
}
impl std___cpp2rust_future_state_long_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_state_long_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_long_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_long_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_state_long_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_long_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<i64> {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_long_;
        std___cpp2rust_future_base::wait(LvalueRef::bind(&raw mut (*this).__base));
        std___cpp2rust_future_base::rethrow(LvalueRef::bind(&raw const (*this).__base));
        return LvalueRef::bind(
            &mut (*((std_unique_ptr_long__std_default_delete_long__::operator_deref(
                LvalueRef::bind(&raw const (*this).value_),
            ))
            .as_ptr() as *mut i64)),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_future_base::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_long_::__VTABLE_0));
        std_unique_ptr_long__std_default_delete_long__::construct(&raw mut (*this).value_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value_));
            }
        });
    }
    pub unsafe fn set_1_long(this: LvalueRef<Self>, value: RvalueRef<i64>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_long_;
        let value = value.as_ptr() as *mut i64;
        std___cpp2rust_future_base::claim(LvalueRef::bind(&raw mut (*this).__base));
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            std_unique_ptr_long__std_default_delete_long__::reset(
                LvalueRef::bind(&raw mut (*this).value_),
                Box::leak(Box::new(*value)) as *mut i64,
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___cpp2rust_future_base::unclaim(LvalueRef::bind(&raw mut (*this).__base));
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
    pub unsafe fn set_result_2_class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49___ref(
        this: LvalueRef<Self>,
        f: LvalueRef<std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__>,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_long_;
        let f =
            f.as_ptr() as *mut std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__;
        {
            temporary!(__tmp_104: i64 = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(__tmp_104 = std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__ :: operator_call ( LvalueRef::bind(&raw mut ( * f ) ) , ) );
                std___cpp2rust_future_state_long_::set_1_long(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_104),
                )
            }
        };
    }
}
impl Destructible for std___cpp2rust_future_state_long_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_long_;
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_long_::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_state_int_ref_ {
    pub __base: std___cpp2rust_future_base,
    value_: *mut i32,
}
impl std___cpp2rust_future_state_int_ref_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_int_ref_>(
            c"St23__cpp2rust_future_stateIRiE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_int_ref_, __base)
                as *mut std___cpp2rust_future_state_int_ref_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_ref_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_int_ref_, __base)
                as *mut std___cpp2rust_future_state_int_ref_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_int_ref_, __base)
                as *mut std___cpp2rust_future_state_int_ref_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
}
impl std___cpp2rust_future_state_int_ref_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_state_int_ref_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ref_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_int_ref_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_state_int_ref_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ref_ {
    pub unsafe fn set(this: LvalueRef<Self>, value: LvalueRef<i32>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_int_ref_;
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_future_base::claim(LvalueRef::bind(&raw mut (*this).__base));
        (*this).value_ = value;
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_int_ref_;
        std___cpp2rust_future_base::wait(LvalueRef::bind(&raw mut (*this).__base));
        std___cpp2rust_future_base::rethrow(LvalueRef::bind(&raw const (*this).__base));
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_future_base::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_int_ref_::__VTABLE_0));
        (&raw mut (*this).value_).write(std::ptr::null_mut());
    }
}
pub unsafe fn __cpp2rust_set_result_117(
    state: LvalueRef<std___cpp2rust_future_state_int_>,
    f: LvalueRef<std___cpp2rust_async_call_int__int__ptr__int___int_>,
) {
    let state = state.as_ptr() as *mut std___cpp2rust_future_state_int_;
    let f = f.as_ptr() as *mut std___cpp2rust_async_call_int__int__ptr__int___int_;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        std___cpp2rust_future_state_int_::set_result_2_class_std___cpp2rust_async_call_int__int__ptr__int___int__ref ( LvalueRef::bind(&raw mut ( * state ) ) , LvalueRef ::bind ( f ) , ) ;
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            std___cpp2rust_future_base::set_exception(
                LvalueRef::bind(&raw mut (*state).__base),
                libcc2rs::current_exception(),
            );
        }
        _ => unreachable!(),
    };
}
pub unsafe fn __cpp2rust_set_result_118(
    state: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    f: LvalueRef<std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ >,
) {
    let state =  state.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let f =  f.as_ptr() as *mut std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_  ;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::set_result_2_class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr__ref ( LvalueRef::bind(&raw mut ( * state ) ) , LvalueRef ::bind ( f ) , ) ;
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            std___cpp2rust_future_base::set_exception(
                LvalueRef::bind(&raw mut (*state).__base),
                libcc2rs::current_exception(),
            );
        }
        _ => unreachable!(),
    };
}
pub unsafe fn __cpp2rust_set_result_119(
    state: LvalueRef<std___cpp2rust_future_state_int_>,
    f: LvalueRef<std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__>,
) {
    let state = state.as_ptr() as *mut std___cpp2rust_future_state_int_;
    let f = f.as_ptr() as *mut std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        std___cpp2rust_future_state_int_::set_result_2_class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23___ref ( LvalueRef::bind(&raw mut ( * state ) ) , LvalueRef ::bind ( f ) , ) ;
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            std___cpp2rust_future_base::set_exception(
                LvalueRef::bind(&raw mut (*state).__base),
                libcc2rs::current_exception(),
            );
        }
        _ => unreachable!(),
    };
}
pub unsafe fn __cpp2rust_set_result_120(
    state: LvalueRef<std___cpp2rust_future_state_int_>,
    f: RvalueRef<FnPtr<fn() -> i32>>,
) {
    let state = state.as_ptr() as *mut std___cpp2rust_future_state_int_;
    let f = f.as_ptr() as *mut FnPtr<fn() -> i32>;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        std___cpp2rust_future_state_int_::set_result_2_class__lambda_at_future_492_34__ref(
            LvalueRef::bind(&raw mut (*state)),
            LvalueRef::bind(f),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            std___cpp2rust_future_base::set_exception(
                LvalueRef::bind(&raw mut (*state).__base),
                libcc2rs::current_exception(),
            );
        }
        _ => unreachable!(),
    };
}
pub unsafe fn __cpp2rust_set_result_121(
    state: LvalueRef<std___cpp2rust_future_state_long_>,
    f: LvalueRef<std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__>,
) {
    let state = state.as_ptr() as *mut std___cpp2rust_future_state_long_;
    let f = f.as_ptr() as *mut std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        std___cpp2rust_future_state_long_::set_result_2_class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49___ref ( LvalueRef::bind(&raw mut ( * state ) ) , LvalueRef ::bind ( f ) , ) ;
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            std___cpp2rust_future_base::set_exception(
                LvalueRef::bind(&raw mut (*state).__base),
                libcc2rs::current_exception(),
            );
        }
        _ => unreachable!(),
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_future_void_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_void__,
}
impl std___cpp2rust_future_void_ {
    pub unsafe fn wait(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std___cpp2rust_future_void_;
        std___cpp2rust_future_base::wait(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_future_void_::state(LvalueRef::bind(this))).as_ptr()
                as *mut std___cpp2rust_future_state_void_))
                .__base,
        ));
    }
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let state = state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(state),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    unsafe fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_void_> {
        let this = this.as_ptr() as *const std___cpp2rust_future_void_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_void__ = &(*this).state_;
            operator_eq_95(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_void__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_void_)),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_future_void_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_future_void_;
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_10(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_future_void_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_future_void_;
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
}
impl Default for std___cpp2rust_future_void_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_future_void_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_void__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_future_int_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_future_int_ {
    pub unsafe fn valid(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_future_int_;
        return !({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_96(LvalueRef::bind(_p), std::ptr::null_mut())
        });
    }
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let state = state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(state),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    unsafe fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.as_ptr() as *const std___cpp2rust_future_int_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_96(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_int_)),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_future_int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_future_int_;
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_future_int_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_future_int_;
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
}
impl Default for std___cpp2rust_future_int_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_future_int_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_int__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { state_ : std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    ) {
        let state =  state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(&raw mut (*this).state_, RvalueRef::bind(state )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }    unsafe fn state ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this =  this.as_ptr() as *const std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * this ) . state_ ;
            operator_eq_97(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef ::bind ( & mut ( * ((std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . state_ ) , ) ).as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 =  _a0.as_ptr() as *const std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_10(&raw mut (*this).state_, LvalueRef::bind(& ( * _a0 ) . state_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(&raw mut (*this).state_, RvalueRef::bind(& mut ( * _a0 ) . state_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn wait_for_3_long_struct_std_ratio_1_(
        this: LvalueRef<Const<Self>>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) -> std_future_status {
        let this =  this.as_ptr() as *const std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let time = time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        if {
            temporary!(__tmp_105: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            libcc2rs::is_lteq({
                let _a: *const std_chrono_duration_long__std_ratio_1__1__ = time;
                temporary!(__tmp_105 = std_chrono_duration_long__std_ratio_1__1__::zero());
                operator_cmp_17(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_105))
            })
        } {
            return {
                temporary!(__tmp_106: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
                {
                    let __object = &raw mut ( * ((std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::state ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . __base ;
                    temporary!(__tmp_106, std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_1(&raw mut __tmp_106) );
                    std___cpp2rust_future_base::wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_106 ) , )
                }
            };
        }
        return {
            temporary!(__tmp_107: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut ( * ((std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::state ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . __base ;
                temporary!(__tmp_107 = __cpp2rust_deadline_102(LvalueRef::bind(time),));
                std___cpp2rust_future_base::wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_107 ) , )
            }
        };
    }
}
impl Default
    for std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { state_ : <std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_future_long_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_long__,
}
impl std___cpp2rust_future_long_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_long__>,
    ) {
        let state = state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_long__;
        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(state),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    unsafe fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_long_> {
        let this = this.as_ptr() as *const std___cpp2rust_future_long_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_long__ = &(*this).state_;
            operator_eq_98(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_long__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_long_)),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_future_long_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_future_long_;
        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_10(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_future_long_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_future_long_;
        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
}
impl Default for std___cpp2rust_future_long_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_future_long_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_long__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_future_int_ref_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_int_ref__,
}
impl std___cpp2rust_future_int_ref_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int_ref__>,
    ) {
        let state = state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int_ref__;
        std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(state),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    unsafe fn state(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_int_ref_> {
        let this = this.as_ptr() as *const std___cpp2rust_future_int_ref_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int_ref__ = &(*this).state_;
            operator_eq_99(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_int_ref__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_int_ref_)),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_future_int_ref_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_future_int_ref_;
        std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_10(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_future_int_ref_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_future_int_ref_;
        std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
}
impl Default for std___cpp2rust_future_int_ref_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_future_int_ref_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_int_ref__>::default(),
            }
        }
    }
}
impl std_future_void_ {
    pub unsafe fn share(this: LvalueRef<Self>, __return: *mut std_shared_future_void_) {
        let this = this.as_ptr() as *mut std_future_void_;
        std_shared_future_void_::constructor_2(__return, RvalueRef::bind(&mut (*this)));
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_promise_void_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_void__,
}
impl std___cpp2rust_promise_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        make_shared_91(&raw mut (*this).state_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std___cpp2rust_promise_void_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_promise_void_;
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn get_future(this: LvalueRef<Self>, __return: *mut std_future_void_) {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_void_;
        std___cpp2rust_future_base::retrieve(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_promise_void_::state(LvalueRef::bind(this))).as_ptr()
                as *mut std___cpp2rust_future_state_void_))
                .__base,
        ));
        {
            temporary!(__tmp_108: std_shared_ptr_std___cpp2rust_future_state_void__ = ZeroInitialization::zero_init());
            std_future_void_::constructor_2(
                __return,
                ParameterObject::bind(temporary!(
                    __tmp_108,
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_10(
                        &raw mut __tmp_108,
                        LvalueRef::bind(&(*this).state_)
                    )
                )),
            )
        };
        return;
    }
    unsafe fn state(this: LvalueRef<Self>) -> LvalueRef<std___cpp2rust_future_state_void_> {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_void_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_void__ = &(*this).state_;
            operator_eq_95(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_void__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_void_)),
        );
    }
    unsafe fn finish_at_thread_exit(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_void_;
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_void__::constructor_10(LvalueRef::bind(
                &(*this).state_
            ))
        );
        __cpp2rust_at_thread_exit_104(lambda!(
            {
                #[copy_constructor(
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_10
                )]
                #[move_constructor(
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12
                )]
                let state: std_shared_ptr_std___cpp2rust_future_state_void__ = {
                    let mut __v: std_shared_ptr_std___cpp2rust_future_state_void__ =
                        ZeroInitialization::zero_init();
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_10(
                        &raw mut __v,
                        LvalueRef::bind(&state),
                    );
                    __v
                };
            },
            || {
                std___cpp2rust_future_base::finish(LvalueRef::bind(
                    &raw mut (*std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                        LvalueRef::bind(&raw const state),
                    ))
                    .__base,
                ));
            }
        ));
    }
}
impl Destructible for std___cpp2rust_promise_void_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_promise_void_;
        if !({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_void__ = &(*this).state_;
            operator_eq_95(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            std___cpp2rust_future_base::abandon(LvalueRef::bind(
                &raw mut (*std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                    LvalueRef::bind(&raw const (*this).state_),
                ))
                .__base,
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_promise_int_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_promise_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        make_shared_90(&raw mut (*this).state_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std___cpp2rust_promise_int_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_promise_int_;
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn get_future(this: LvalueRef<Self>, __return: *mut std_future_int_) {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_int_;
        std___cpp2rust_future_base::retrieve(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_promise_int_::state(LvalueRef::bind(this))).as_ptr()
                as *mut std___cpp2rust_future_state_int_))
                .__base,
        ));
        {
            temporary!(__tmp_109: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_future_int_::constructor_2(
                __return,
                ParameterObject::bind(temporary!(
                    __tmp_109,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                        &raw mut __tmp_109,
                        LvalueRef::bind(&(*this).state_)
                    )
                )),
            )
        };
        return;
    }
    unsafe fn state(this: LvalueRef<Self>) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_int_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_96(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_int_)),
        );
    }
}
impl Destructible for std___cpp2rust_promise_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_promise_int_;
        if !({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_96(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            std___cpp2rust_future_base::abandon(LvalueRef::bind(
                &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                    LvalueRef::bind(&raw const (*this).state_),
                ))
                .__base,
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_promise_int_ref_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_int_ref__,
}
impl std___cpp2rust_promise_int_ref_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        make_shared_92(&raw mut (*this).state_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std___cpp2rust_promise_int_ref_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_promise_int_ref_;
        std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn get_future(this: LvalueRef<Self>, __return: *mut std_future_int_ref_) {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_int_ref_;
        std___cpp2rust_future_base::retrieve(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_promise_int_ref_::state(LvalueRef::bind(this))).as_ptr()
                as *mut std___cpp2rust_future_state_int_ref_))
                .__base,
        ));
        {
            temporary!(__tmp_110: std_shared_ptr_std___cpp2rust_future_state_int_ref__ = ZeroInitialization::zero_init());
            std_future_int_ref_::constructor_2(
                __return,
                ParameterObject::bind(temporary!(
                    __tmp_110,
                    std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_10(
                        &raw mut __tmp_110,
                        LvalueRef::bind(&(*this).state_)
                    )
                )),
            )
        };
        return;
    }
    unsafe fn state(this: LvalueRef<Self>) -> LvalueRef<std___cpp2rust_future_state_int_ref_> {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_int_ref_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int_ref__ = &(*this).state_;
            operator_eq_99(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_int_ref__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_int_ref_)),
        );
    }
}
impl Destructible for std___cpp2rust_promise_int_ref_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_promise_int_ref_;
        if !({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int_ref__ = &(*this).state_;
            operator_eq_99(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            std___cpp2rust_future_base::abandon(LvalueRef::bind(
                &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int_ref__::operator_arrow(
                    LvalueRef::bind(&raw const (*this).state_),
                ))
                .__base,
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_task_int__int__int_ {
    pub __vptr: VPtr<std___cpp2rust_task_int__int__int__VTable>,
}
pub struct std___cpp2rust_task_int__int__int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_task_int__int__int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_task_int__int__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_task_int__int__int_),
    pub run: unsafe fn(
        LvalueRef<std___cpp2rust_task_int__int__int_>,
        LvalueRef<std___cpp2rust_future_state_int_>,
        i32,
        i32,
    ),
}
impl std___cpp2rust_task_int__int__int_ {
    const __VTABLE_0: std___cpp2rust_task_int__int__int__VTable =
        std___cpp2rust_task_int__int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_task_int__int__int_>(
                c"St15__cpp2rust_taskIiJiiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            run: |__this, __a0, __a1, __a2| pure_virtual_call(),
        };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_task_int__int__int_>,
        __a0: LvalueRef<std___cpp2rust_future_state_int_>,
        __a1: i32,
        __a2: i32,
    ) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_task_int__int__int_))
            .__vptr
            .get()
            .run;
        __f(this, __a0, __a1, __a2)
    }
}
impl std___cpp2rust_task_int__int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_task_int__int__int_) {
        let __p = __p as *mut std___cpp2rust_task_int__int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_task_int__int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_task_int__int__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_task_int__int__int_;
        let __p = __p as *mut std___cpp2rust_task_int__int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_task_int__int__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_task_int__int__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_task_int__int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_task_int__int__int_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_task_int__int__int_::__VTABLE_0));
    }
}
impl std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>;
        std___cpp2rust_task_int__int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    pub __base: std___cpp2rust_task_int__int__int_,
    f_: FnPtr<fn(i32, i32) -> i32>,
}
impl std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    const __VTABLE_0: std___cpp2rust_task_int__int__int__VTable =
        std___cpp2rust_task_int__int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_,
            >(c"St24__cpp2rust_task_functionIZ4mainE3$_0iJiiEE"),
            __cast: |__this, __type| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_, __base) as *mut std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_  ;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>() { return __p.cast(); }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_, __base) as *mut std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_  ;
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_, __base) as *mut std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            run: |__this, __a0, __a1, __a2| unsafe {
                std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_task_int__int__int_  , std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_, __base) as *mut std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_  ), __a0,__a1,__a2,)
            },
        };
    pub unsafe fn run_virtual(
        this: LvalueRef<
            std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_,
        >,
        __a0: LvalueRef<std___cpp2rust_future_state_int_>,
        __a1: i32,
        __a2: i32,
    ) {
        std___cpp2rust_task_int__int__int_::run_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_  , __base) as *mut std___cpp2rust_task_int__int__int_  ), __a0,__a1,__a2,)
    }
}
impl std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_task_int__int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_task_int__int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    pub unsafe fn run(
        this: LvalueRef<Self>,
        state: LvalueRef<std___cpp2rust_future_state_int_>,
        mut args_1: i32,
        mut args_2: i32,
    ) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_;
        let state = state.as_ptr() as *mut std___cpp2rust_future_state_int_;
        {
            temporary!(__tmp_111: FnPtr<fn() -> i32 > = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_111 = lambda!(
                        {
                            let this_ : *mut std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ = this ;
                            let args_1: *mut i32 = &mut args_1;
                            let args_2: *mut i32 = &mut args_2;
                        },
                        || -> i32 {
                            return {
                                let _args_1: *mut i32 = args_1;
                                let _args_2: *mut i32 = args_2;
                                __invoke_r_46(
                                    LvalueRef::bind(&mut (*this_).f_),
                                    RvalueRef::bind(_args_1),
                                    RvalueRef::bind(_args_2),
                                )
                            };
                        }
                    )
                );
                __cpp2rust_set_result_120(LvalueRef::bind(state), RvalueRef::bind(&mut __tmp_111))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_;
        std___cpp2rust_task_int__int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_;
        std___cpp2rust_task_int__int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    pub __base: std___cpp2rust_future_state_int_,
    f_: std___cpp2rust_async_call_int__int__ptr__int___int_,
    called_: std_atomic_bool_,
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >(c"St25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiPFiiEJiEEE"),
        __cast: |__this, __type| unsafe {
            let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>() { return __p.cast(); }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() {
                return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_int_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| unsafe {
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::is_deferred(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_future_base  , std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base.__base) as *const std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ), )
        },
        complete: |__this| unsafe {
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::complete(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_future_base  , std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ), )
        },
    };
    pub unsafe fn is_deferred_virtual(
        this: LvalueRef<Const<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>>,
    ) -> bool {
        std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  , __base.__base) as *const std___cpp2rust_future_base  ), )
    }
    pub unsafe fn complete_virtual(
        this: LvalueRef<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        std___cpp2rust_future_base::complete_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  , __base.__base) as *mut std___cpp2rust_future_base  ), )
    }
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    ) {
        let __p = base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        let __p =  this.as_ptr() as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
        let __p = base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: RvalueRef<std___cpp2rust_async_call_int__int__ptr__int___int_>,
    ) {
        let f = f.as_ptr() as *mut std___cpp2rust_async_call_int__int__ptr__int___int_;
        std___cpp2rust_future_state_int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::__VTABLE_0));
        (&raw mut (*this).f_).write(*f);
        std_atomic_bool_::constructor_2(&raw mut (*this).called_, false);
    }
    pub unsafe fn is_deferred(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
        return !(std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
            LvalueRef::bind(&raw const (*this).called_.__base),
            *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_72),
        ));
    }
    pub unsafe fn complete(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
        if !(std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange(
            LvalueRef::bind(&raw const (*this).called_.__base),
            true,
            *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_72),
        )) {
            {
                let _state: *mut std___cpp2rust_future_state_int_ = &mut (*this).__base;
                let _f: *mut std___cpp2rust_async_call_int__int__ptr__int___int_ = &mut (*this).f_;
                __cpp2rust_set_result_117(LvalueRef::bind(_state), LvalueRef::bind(_f))
            };
            std___cpp2rust_future_base::finish(LvalueRef::bind(&raw mut (*this).__base.__base));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { pub __base : std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ , f_ : std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ , called_ : std_atomic_bool_ , }
impl std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(c"St25__cpp2rust_deferred_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEESt21__cpp2rust_async_callIS5_Z4mainE3$_0JiPKcEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base.__base) as *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base.__base) as *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base.__base) as *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::is_deferred(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_future_base  , std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base.__base) as *const std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ), ) },complete: |__this, | unsafe { std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::complete(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_future_base  , std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base.__base) as *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ), ) },}; pub unsafe fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>>, )  -> bool { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  , __base.__base) as *const std___cpp2rust_future_base  ), ) } pub unsafe fn complete_virtual(this: LvalueRef<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>, ) { std___cpp2rust_future_base::complete_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  , __base.__base) as *mut std___cpp2rust_future_base  ), ) } }
impl std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ ) { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>) { let __p =  this.as_ptr() as *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ >, ) { let f =  f.as_ptr() as *mut std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_  ; std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .clone() ); std_atomic_bool_::constructor_2(&raw mut (*this).called_, false ) ;
} pub unsafe fn is_deferred ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; return ! ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(&raw const ( * this ) . called_ . __base ) ,  *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_72)  , ) ) ;
} pub unsafe fn complete ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; if ! ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange ( LvalueRef::bind(&raw const ( * this ) . called_ . __base ) , true ,  *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_72)  , ) ) {   { let _state: *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & mut ( * this ) . __base ; let _f: *mut std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_  = & mut ( * this ) . f_ ; __cpp2rust_set_result_118 ( LvalueRef ::bind ( _state ) , LvalueRef ::bind ( _f ) , ) }   ;
std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * this ) . __base . __base ) , ) ;
} } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___
{
    pub __base: std___cpp2rust_future_state_int_,
    f_: std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__,
    called_: std_atomic_bool_,
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(c"St25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_int_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::is_deferred(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_future_base  , std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base.__base) as *const std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ), ) },complete: |__this, | unsafe { std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::complete(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_future_base  , std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ), ) },}; pub unsafe fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>>, )  -> bool { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  , __base.__base) as *const std___cpp2rust_future_base  ), ) } pub unsafe fn complete_virtual(this: LvalueRef<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>, ) { std___cpp2rust_future_base::complete_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  , __base.__base) as *mut std___cpp2rust_future_base  ), ) } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ ) { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>) { let __p =  this.as_ptr() as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__ >, ) { let f =  f.as_ptr() as *mut std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__  ; std___cpp2rust_future_state_int_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .clone() ); std_atomic_bool_::constructor_2(&raw mut (*this).called_, false ) ;
} pub unsafe fn is_deferred ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; return ! ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(&raw const ( * this ) . called_ . __base ) ,  *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_72)  , ) ) ;
} pub unsafe fn complete ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; if ! ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange ( LvalueRef::bind(&raw const ( * this ) . called_ . __base ) , true ,  *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_72)  , ) ) {   { let _state: *mut std___cpp2rust_future_state_int_  = & mut ( * this ) . __base ; let _f: *mut std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__  = & mut ( * this ) . f_ ; __cpp2rust_set_result_119 ( LvalueRef ::bind ( _state ) , LvalueRef ::bind ( _f ) , ) }   ;
std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * this ) . __base . __base ) , ) ;
} } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___
{
    pub __base: std___cpp2rust_future_state_long_,
    f_: std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__,
    called_: std_atomic_bool_,
}
impl std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(c"St25__cpp2rust_deferred_stateIlSt21__cpp2rust_async_callIlZ4mainE3$_0JEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base.__base) as *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_long_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_long_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base.__base) as *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base.__base) as *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::is_deferred(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_future_base  , std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base.__base) as *const std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ), ) },complete: |__this, | unsafe { std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::complete(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_future_base  , std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base.__base) as *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ), ) },}; pub unsafe fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>>, )  -> bool { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  , __base.__base) as *const std___cpp2rust_future_base  ), ) } pub unsafe fn complete_virtual(this: LvalueRef<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>, ) { std___cpp2rust_future_base::complete_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  , __base.__base) as *mut std___cpp2rust_future_base  ), ) } }
impl std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ ) { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>) { let __p =  this.as_ptr() as *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__ >, ) { let f =  f.as_ptr() as *mut std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__  ; std___cpp2rust_future_state_long_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .clone() ); std_atomic_bool_::constructor_2(&raw mut (*this).called_, false ) ;
} pub unsafe fn is_deferred ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; return ! ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(&raw const ( * this ) . called_ . __base ) ,  *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_72)  , ) ) ;
} pub unsafe fn complete ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; if ! ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange ( LvalueRef::bind(&raw const ( * this ) . called_ . __base ) , true ,  *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_72)  , ) ) {   { let _state: *mut std___cpp2rust_future_state_long_  = & mut ( * this ) . __base ; let _f: *mut std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__  = & mut ( * this ) . f_ ; __cpp2rust_set_result_121 ( LvalueRef ::bind ( _state ) , LvalueRef ::bind ( _f ) , ) }   ;
std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * this ) . __base . __base ) , ) ;
} } }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    pub __base: std___cpp2rust_future_state_int_,
    f_: std___cpp2rust_async_call_int__int__ptr__int___int_,
    thread_: std_thread,
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >(c"St22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiPFiiEJiEEE"),
        __cast: |__this, __type| unsafe {
            let __p =  derived_ptr!(__this, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>() { return __p.cast(); }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() {
                return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_int_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    ) {
        let __p = base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        let __p =  this.as_ptr() as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
        let __p = base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: RvalueRef<std___cpp2rust_async_call_int__int__ptr__int___int_>,
    ) {
        let f = f.as_ptr() as *mut std___cpp2rust_async_call_int__int__ptr__int___int_;
        std___cpp2rust_future_state_int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::__VTABLE_0));
        (&raw mut (*this).f_).write(*f);
        (&raw mut (*this).thread_).write(<std_thread>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
            }
        });
        {
            temporary!(__tmp_113: MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> > = ZeroInitialization::zero_init());
            temporary!(__tmp_114: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ = ZeroInitialization::zero_init());
            temporary!(__tmp_112: std_thread = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_112, std_thread::constructor_2_3(&raw mut __tmp_112, RvalueRef::bind(temporary!(__tmp_113 = MemberFunctionPointer::new ( Some(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::run as unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)) ) ) ), RvalueRef::bind(temporary!(__tmp_114 = this ) )) );
                assign!((*this).thread_ = RvalueRef(__tmp_112))
            }
        };
    }
    unsafe fn run(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
        {
            let _state: *mut std___cpp2rust_future_state_int_ = &mut (*this).__base;
            let _f: *mut std___cpp2rust_async_call_int__int__ptr__int___int_ = &mut (*this).f_;
            __cpp2rust_set_result_117(LvalueRef::bind(_state), LvalueRef::bind(_f))
        };
        std___cpp2rust_future_base::finish(LvalueRef::bind(&raw mut (*this).__base.__base));
    }
}
impl Destructible
    for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  ;
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::__VTABLE_0));
        std_thread::join(LvalueRef::bind(&raw mut (*this).thread_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { pub __base : std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ , f_ : std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ , thread_ : std_thread , }
impl std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(c"St22__cpp2rust_async_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEESt21__cpp2rust_async_callIS5_Z4mainE3$_0JiPKcEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base.__base) as *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base.__base) as *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base.__base) as *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_future_base::is_deferred(LvalueRef::bind( __this.as_ptr() as *const std___cpp2rust_future_base  ), ) },complete: |__this, | unsafe { std___cpp2rust_future_base::complete(LvalueRef::bind( __this.as_ptr() as *mut std___cpp2rust_future_base  ), ) },}; }
impl std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ ) { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>) { let __p =  this.as_ptr() as *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ >, ) { let f =  f.as_ptr() as *mut std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_  ; std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .clone() ); (&raw mut (*this).thread_).write(<std_thread >::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
 } }); { temporary!(__tmp_116: MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> > = ZeroInitialization::zero_init());temporary!(__tmp_117: *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ = ZeroInitialization::zero_init());temporary!(__tmp_115: std_thread = ZeroInitialization::zero_init());  { temporary!(__tmp_115, std_thread::constructor_2_4(&raw mut __tmp_115, RvalueRef::bind(temporary!(__tmp_116 = MemberFunctionPointer::new ( Some(std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::run as unsafe fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)) ) ) ), RvalueRef::bind(temporary!(__tmp_117 = this ) )) ); assign!(( * this ) . thread_  = RvalueRef(__tmp_115)) }   } ;
} unsafe fn run ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ;   { let _state: *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & mut ( * this ) . __base ; let _f: *mut std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_  = & mut ( * this ) . f_ ; __cpp2rust_set_result_118 ( LvalueRef ::bind ( _state ) , LvalueRef ::bind ( _f ) , ) }   ;
std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * this ) . __base . __base ) , ) ;
} }
impl Destructible for std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  ; (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::__VTABLE_0)); std_thread::join ( LvalueRef::bind(&raw mut ( * this ) . thread_ ) , ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
} unsafe fn delete_object(this: *mut Self) { Self::delete_virtual(this) } }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___
{
    pub __base: std___cpp2rust_future_state_int_,
    f_: std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__,
    thread_: std_thread,
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(c"St22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_int_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_future_base::is_deferred(LvalueRef::bind( __this.as_ptr() as *const std___cpp2rust_future_base  ), ) },complete: |__this, | unsafe { std___cpp2rust_future_base::complete(LvalueRef::bind( __this.as_ptr() as *mut std___cpp2rust_future_base  ), ) },}; }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ ) { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>) { let __p =  this.as_ptr() as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__ >, ) { let f =  f.as_ptr() as *mut std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__  ; std___cpp2rust_future_state_int_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .clone() ); (&raw mut (*this).thread_).write(<std_thread >::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
 } }); { temporary!(__tmp_119: MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> > = ZeroInitialization::zero_init());temporary!(__tmp_120: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ = ZeroInitialization::zero_init());temporary!(__tmp_118: std_thread = ZeroInitialization::zero_init());  { temporary!(__tmp_118, std_thread::constructor_2_5(&raw mut __tmp_118, RvalueRef::bind(temporary!(__tmp_119 = MemberFunctionPointer::new ( Some(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::run as unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)) ) ) ), RvalueRef::bind(temporary!(__tmp_120 = this ) )) ); assign!(( * this ) . thread_  = RvalueRef(__tmp_118)) }   } ;
} unsafe fn run ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ;   { let _state: *mut std___cpp2rust_future_state_int_  = & mut ( * this ) . __base ; let _f: *mut std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__  = & mut ( * this ) . f_ ; __cpp2rust_set_result_119 ( LvalueRef ::bind ( _state ) , LvalueRef ::bind ( _f ) , ) }   ;
std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * this ) . __base . __base ) , ) ;
} }
impl Destructible for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  ; (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::__VTABLE_0)); std_thread::join ( LvalueRef::bind(&raw mut ( * this ) . thread_ ) , ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
} unsafe fn delete_object(this: *mut Self) { Self::delete_virtual(this) } }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___
{
    pub __base: std___cpp2rust_future_state_long_,
    f_: std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__,
    thread_: std_thread,
}
impl std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(c"St22__cpp2rust_async_stateIlSt21__cpp2rust_async_callIlZ4mainE3$_0JEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base.__base) as *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_long_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_long_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base.__base) as *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base.__base) as *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_future_base::is_deferred(LvalueRef::bind( __this.as_ptr() as *const std___cpp2rust_future_base  ), ) },complete: |__this, | unsafe { std___cpp2rust_future_base::complete(LvalueRef::bind( __this.as_ptr() as *mut std___cpp2rust_future_base  ), ) },}; }
impl std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ ) { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>) { let __p =  this.as_ptr() as *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__ >, ) { let f =  f.as_ptr() as *mut std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__  ; std___cpp2rust_future_state_long_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .clone() ); (&raw mut (*this).thread_).write(<std_thread >::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
 } }); { temporary!(__tmp_122: MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> > = ZeroInitialization::zero_init());temporary!(__tmp_123: *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ = ZeroInitialization::zero_init());temporary!(__tmp_121: std_thread = ZeroInitialization::zero_init());  { temporary!(__tmp_121, std_thread::constructor_2_9(&raw mut __tmp_121, RvalueRef::bind(temporary!(__tmp_122 = MemberFunctionPointer::new ( Some(std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::run as unsafe fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)) ) ) ), RvalueRef::bind(temporary!(__tmp_123 = this ) )) ); assign!(( * this ) . thread_  = RvalueRef(__tmp_121)) }   } ;
} unsafe fn run ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ;   { let _state: *mut std___cpp2rust_future_state_long_  = & mut ( * this ) . __base ; let _f: *mut std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__  = & mut ( * this ) . f_ ; __cpp2rust_set_result_121 ( LvalueRef ::bind ( _state ) , LvalueRef ::bind ( _f ) , ) }   ;
std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * this ) . __base . __base ) , ) ;
} }
impl Destructible for std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  ; (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::__VTABLE_0)); std_thread::join ( LvalueRef::bind(&raw mut ( * this ) . thread_ ) , ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
} unsafe fn delete_object(this: *mut Self) { Self::delete_virtual(this) } }
impl std___cpp2rust_async_call_int__int__ptr__int___int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: TrueType,
        f: Option<unsafe fn(i32) -> i32>,
        values: RvalueRef<i32>,
    ) {
        let values = values.as_ptr() as *mut i32;
        (&raw mut (*this).f_).write(f);
        std_tuple_int_::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values));
    }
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
pub struct std___cpp2rust_async_call_int__int__ptr__int___int_ {
    f_: Option<unsafe fn(i32) -> i32>,
    args_: std_tuple_int_,
}
impl std___cpp2rust_async_call_int__int__ptr__int___int_ {
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_async_call_int__int__ptr__int___int_;
        return std___cpp2rust_async_call_int__int__ptr__int___int_::call_3_0(
            LvalueRef::bind(this),
            <std___cpp2rust_indices_0_>::default(),
        );
    }
    unsafe fn call_3_0(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0_) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_async_call_int__int__ptr__int___int_;
        return {
            let _f: *mut Option<unsafe fn(i32) -> i32> = &mut ((*this).f_);
            let _args: *mut i32 =
                (get_62(LvalueRef::bind(&mut (*this).args_))).as_ptr() as *mut i32;
            __invoke_32(RvalueRef::bind(_f), RvalueRef::bind(_args))
        };
    }
}
impl std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: TrueType , f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,ParameterObject<Vec<libc::c_char> >,)> >, values_2: RvalueRef<i32 >, values_3: *const [ libc::c_char ; 2] , ) { let f =  f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,ParameterObject<Vec<libc::c_char> >,)>  ; let values_2 =  values_2.as_ptr() as *mut i32  ; (&raw mut (*this).f_).write(( * f ) .move_from() ); std_tuple_int__const_char_ptr_::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values_2 ), values_3 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_
{
    f_: FnPtr<fn(*mut Vec<libc::c_char>, i32, ParameterObject<Vec<libc::c_char>>)>,
    args_: std_tuple_int__const_char_ptr_,
}
impl std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ { pub unsafe fn operator_call ( this: LvalueRef<Self> , __return: *mut Vec<libc::c_char> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_  ; std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_::call_3_0_1 ( LvalueRef::bind(this ) , __return , <std___cpp2rust_indices_0__1_ >::default() , ) ;
return ;
;
} unsafe fn call_3_0_1 ( this: LvalueRef<Self> , __return: *mut Vec<libc::c_char> , mut _a0 : std___cpp2rust_indices_0__1_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_  ;   { let _f: *mut FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,ParameterObject<Vec<libc::c_char> >,)>  = & mut ( * this ) . f_ ; let _args_1: *mut i32  =  (get_64 ( LvalueRef ::bind ( & mut ( * this ) . args_ ) , ) ).as_ptr() as *mut i32   ; let _args_2: *mut *const libc::c_char  =  (get_65 ( LvalueRef ::bind ( & mut ( * this ) . args_ ) , ) ).as_ptr() as *mut *const libc::c_char   ; __invoke_34 ( __return , RvalueRef ::bind ( _f ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) }   ;
return ;
;
} }
impl std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: TrueType,
        f: RvalueRef<FnPtr<fn() -> i32>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn() -> i32>;
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__ {
    f_: FnPtr<fn() -> i32>,
    args_: std_tuple__,
}
impl std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__ {
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this =
            this.as_ptr() as *mut std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__;
        return std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) -> i32 {
        let this =
            this.as_ptr() as *mut std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__;
        return __invoke_37(RvalueRef::bind(&mut (*this).f_));
    }
}
impl std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: TrueType,
        f: RvalueRef<FnPtr<fn() -> i64>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn() -> i64>;
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__ {
    f_: FnPtr<fn() -> i64>,
    args_: std_tuple__,
}
impl std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__ {
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> i64 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__;
        return std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) -> i64 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__;
        return __invoke_44(RvalueRef::bind(&mut (*this).f_));
    }
}
pub unsafe fn async_122(
    __return: *mut std_future_int_,
    mut policy: std_launch,
    f: Option<unsafe fn(i32) -> i32>,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    let mut state: std_shared_ptr_std___cpp2rust_future_state_int__ =
        <std_shared_ptr_std___cpp2rust_future_state_int__>::default();
    let _dtor_state = DestroyGuard::new(&raw mut state);
    if ({
        let _a: std_launch = policy;
        operator_bitand_114(_a, std_launch_async)
    }) == (std_launch_async)
    {
        match ::libcc2rs::catch::<()>(&["St12system_error"], || unsafe {
            object!(
                call,
                std___cpp2rust_async_call_int__int__ptr__int___int_::constructor_1_1(
                    TrueType,
                    f,
                    RvalueRef::bind(args)
                )
            );
            std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  = Box::leak(Box::new(<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >::zero_init())); std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
            {
                temporary!(__tmp_124: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
                std_future_int_::constructor_2(
                    __return,
                    ParameterObject::bind(temporary!(
                        __tmp_124,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                            &raw mut __tmp_124,
                            RvalueRef::bind(&mut state)
                        )
                    )),
                )
            };
            return ::libcc2rs::Flow::Return(());
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_system_error>("St12system_error") {
                    let error: *const std_system_error = __thrown;
                    if {
                        temporary!(__tmp_125: std_error_condition = ZeroInitialization::zero_init());
                        (!({
                            let _a: *const std_error_code =
                                (std_system_error::code(LvalueRef::bind(&raw const (*error))))
                                    .as_ptr()
                                    as *const std_error_code;
                            temporary!(
                                __tmp_125,
                                std_error_condition::constructor_3_1(
                                    &raw mut __tmp_125,
                                    std_errc_resource_unavailable_try_again
                                )
                            );
                            operator_eq_86(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_125))
                        })) || (({
                            let _a: std_launch = policy;
                            operator_bitand_114(_a, std_launch_deferred)
                        }) != (std_launch_deferred))
                    } {
                        ::libcc2rs::rethrow();
                    }
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
    object!(
        call,
        std___cpp2rust_async_call_int__int__ptr__int___int_::constructor_1_1(
            TrueType,
            f,
            RvalueRef::bind(args)
        )
    );
    std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  = Box::leak(Box::new(<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >::zero_init())); std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
    {
        temporary!(__tmp_126: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
        std_future_int_::constructor_2(
            __return,
            ParameterObject::bind(temporary!(
                __tmp_126,
                std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                    &raw mut __tmp_126,
                    RvalueRef::bind(&mut state)
                )
            )),
        )
    };
    return;
}
pub unsafe fn async_123(
    __return: *mut std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    mut policy: std_launch,
    f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32, ParameterObject<Vec<libc::c_char>>)>>,
    args_2: RvalueRef<i32>,
    args_3: *const [libc::c_char; 2],
) {
    let f = f.as_ptr()
        as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32, ParameterObject<Vec<libc::c_char>>)>;
    let args_2 = args_2.as_ptr() as *mut i32;
    let mut state : std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ = <std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() ;
    let _dtor_state = DestroyGuard::new(&raw mut state);
    if ({
        let _a: std_launch = policy;
        operator_bitand_114(_a, std_launch_async)
    }) == (std_launch_async)
    {
        match ::libcc2rs::catch::<()>(&["St12system_error"], || unsafe {
            object!(call, std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_::constructor_1_1(TrueType , RvalueRef::bind(f ), RvalueRef::bind(args_2 ), args_3 ));
            std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::reset_26_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  = Box::leak(Box::new(<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >::zero_init())); std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
            {
                temporary!(__tmp_127: std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());
                std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(__return, ParameterObject::bind(temporary!(__tmp_127, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(&raw mut __tmp_127, RvalueRef::bind(& mut state )) )) )
            };
            return ::libcc2rs::Flow::Return(());
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_system_error>("St12system_error") {
                    let error: *const std_system_error = __thrown;
                    if {
                        temporary!(__tmp_128: std_error_condition = ZeroInitialization::zero_init());
                        (!({
                            let _a: *const std_error_code =
                                (std_system_error::code(LvalueRef::bind(&raw const (*error))))
                                    .as_ptr()
                                    as *const std_error_code;
                            temporary!(
                                __tmp_128,
                                std_error_condition::constructor_3_1(
                                    &raw mut __tmp_128,
                                    std_errc_resource_unavailable_try_again
                                )
                            );
                            operator_eq_86(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_128))
                        })) || (({
                            let _a: std_launch = policy;
                            operator_bitand_114(_a, std_launch_deferred)
                        }) != (std_launch_deferred))
                    } {
                        ::libcc2rs::rethrow();
                    }
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
    object!(call, std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_::constructor_1_1(TrueType , RvalueRef::bind(f ), RvalueRef::bind(args_2 ), args_3 ));
    std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::reset_26_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  = Box::leak(Box::new(<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >::zero_init())); std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
    {
        temporary!(__tmp_129: std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());
        std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(__return, ParameterObject::bind(temporary!(__tmp_129, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(&raw mut __tmp_129, RvalueRef::bind(& mut state )) )) )
    };
    return;
}
pub unsafe fn async_124(
    __return: *mut std_future_long_,
    mut policy: std_launch,
    f: RvalueRef<FnPtr<fn() -> i64>>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn() -> i64>;
    let mut state: std_shared_ptr_std___cpp2rust_future_state_long__ =
        <std_shared_ptr_std___cpp2rust_future_state_long__>::default();
    let _dtor_state = DestroyGuard::new(&raw mut state);
    if ({
        let _a: std_launch = policy;
        operator_bitand_114(_a, std_launch_async)
    }) == (std_launch_async)
    {
        match ::libcc2rs::catch::<()>(&["St12system_error"], || unsafe {
            object!(
                call,
                std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__::constructor_1_1(
                    TrueType,
                    RvalueRef::bind(f)
                )
            );
            std_shared_ptr_std___cpp2rust_future_state_long__::reset_26_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  = Box::leak(Box::new(<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >::zero_init())); std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
            {
                temporary!(__tmp_130: std_shared_ptr_std___cpp2rust_future_state_long__ = ZeroInitialization::zero_init());
                std_future_long_::constructor_2(
                    __return,
                    ParameterObject::bind(temporary!(
                        __tmp_130,
                        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(
                            &raw mut __tmp_130,
                            RvalueRef::bind(&mut state)
                        )
                    )),
                )
            };
            return ::libcc2rs::Flow::Return(());
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_system_error>("St12system_error") {
                    let error: *const std_system_error = __thrown;
                    if {
                        temporary!(__tmp_131: std_error_condition = ZeroInitialization::zero_init());
                        (!({
                            let _a: *const std_error_code =
                                (std_system_error::code(LvalueRef::bind(&raw const (*error))))
                                    .as_ptr()
                                    as *const std_error_code;
                            temporary!(
                                __tmp_131,
                                std_error_condition::constructor_3_1(
                                    &raw mut __tmp_131,
                                    std_errc_resource_unavailable_try_again
                                )
                            );
                            operator_eq_86(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_131))
                        })) || (({
                            let _a: std_launch = policy;
                            operator_bitand_114(_a, std_launch_deferred)
                        }) != (std_launch_deferred))
                    } {
                        ::libcc2rs::rethrow();
                    }
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
    object!(
        call,
        std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__::constructor_1_1(
            TrueType,
            RvalueRef::bind(f)
        )
    );
    std_shared_ptr_std___cpp2rust_future_state_long__::reset_26_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  = Box::leak(Box::new(<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >::zero_init())); std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
    {
        temporary!(__tmp_132: std_shared_ptr_std___cpp2rust_future_state_long__ = ZeroInitialization::zero_init());
        std_future_long_::constructor_2(
            __return,
            ParameterObject::bind(temporary!(
                __tmp_132,
                std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(
                    &raw mut __tmp_132,
                    RvalueRef::bind(&mut state)
                )
            )),
        )
    };
    return;
}
pub unsafe fn async_125(
    __return: *mut std_future_int_,
    mut policy: std_launch,
    f: RvalueRef<FnPtr<fn() -> i32>>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn() -> i32>;
    let mut state: std_shared_ptr_std___cpp2rust_future_state_int__ =
        <std_shared_ptr_std___cpp2rust_future_state_int__>::default();
    let _dtor_state = DestroyGuard::new(&raw mut state);
    if ({
        let _a: std_launch = policy;
        operator_bitand_114(_a, std_launch_async)
    }) == (std_launch_async)
    {
        match ::libcc2rs::catch::<()>(&["St12system_error"], || unsafe {
            object!(
                call,
                std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__::constructor_1_1(
                    TrueType,
                    RvalueRef::bind(f)
                )
            );
            std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  = Box::leak(Box::new(<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >::zero_init())); std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
            {
                temporary!(__tmp_133: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
                std_future_int_::constructor_2(
                    __return,
                    ParameterObject::bind(temporary!(
                        __tmp_133,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                            &raw mut __tmp_133,
                            RvalueRef::bind(&mut state)
                        )
                    )),
                )
            };
            return ::libcc2rs::Flow::Return(());
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_system_error>("St12system_error") {
                    let error: *const std_system_error = __thrown;
                    if {
                        temporary!(__tmp_134: std_error_condition = ZeroInitialization::zero_init());
                        (!({
                            let _a: *const std_error_code =
                                (std_system_error::code(LvalueRef::bind(&raw const (*error))))
                                    .as_ptr()
                                    as *const std_error_code;
                            temporary!(
                                __tmp_134,
                                std_error_condition::constructor_3_1(
                                    &raw mut __tmp_134,
                                    std_errc_resource_unavailable_try_again
                                )
                            );
                            operator_eq_86(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_134))
                        })) || (({
                            let _a: std_launch = policy;
                            operator_bitand_114(_a, std_launch_deferred)
                        }) != (std_launch_deferred))
                    } {
                        ::libcc2rs::rethrow();
                    }
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
    object!(
        call,
        std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__::constructor_1_1(
            TrueType,
            RvalueRef::bind(f)
        )
    );
    std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  = Box::leak(Box::new(<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >::zero_init())); std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
    {
        temporary!(__tmp_135: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
        std_future_int_::constructor_2(
            __return,
            ParameterObject::bind(temporary!(
                __tmp_135,
                std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                    &raw mut __tmp_135,
                    RvalueRef::bind(&mut state)
                )
            )),
        )
    };
    return;
}
pub unsafe fn async_126(__return: *mut std_future_int_, f: RvalueRef<FnPtr<fn() -> i32>>) {
    let f = f.as_ptr() as *mut FnPtr<fn() -> i32>;
    async_125(
        __return,
        operator_bitor_115(std_launch_async, std_launch_deferred),
        RvalueRef::bind(f),
    );
    return;
}
static mut category_113: libcc2rs::LazyStatic<std___cpp2rust_future_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_future_category = {
                let mut __v: std___cpp2rust_future_category = ZeroInitialization::zero_init();
                std___cpp2rust_future_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_113,
                )))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_latch {
    mutex_: std_mutex,
    cond_: std_condition_variable,
    count_: isize,
}
impl std_latch {
    pub unsafe fn max() -> isize {
        return 9223372036854775807_i64 as isize;
    }
    pub unsafe fn constructor_1(this: *mut Self, mut expected: isize) {
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
            }
        });
        std_condition_variable::constructor_1(&raw mut (*this).cond_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cond_));
            }
        });
        (&raw mut (*this).count_).write(expected);
    }
    pub unsafe fn count_down(this: LvalueRef<Self>, mut n: isize) {
        let this = this.as_ptr() as *mut std_latch;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).count_ -= n;
        if ((*this).count_) == (0_isize) {
            std_condition_variable::notify_all(LvalueRef::bind(&raw mut (*this).cond_));
        }
    }
    pub unsafe fn try_wait(this: LvalueRef<Const<Self>>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_latch;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(
                &mut (*(&raw const (*this).mutex_).cast_mut())
            ))
        );
        return ((*this).count_) == (0_isize);
    }
    pub unsafe fn wait(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_latch;
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(
                &mut (*(&raw const (*this).mutex_).cast_mut())
            ))
        );
        'loop_: while ((*this).count_) != (0_isize) {
            std_condition_variable::wait(
                LvalueRef::bind(&raw mut (*(&raw const (*this).cond_).cast_mut())),
                LvalueRef::bind(&mut lock),
            );
        }
    }
    pub unsafe fn arrive_and_wait(this: LvalueRef<Self>, mut n: isize) {
        let this = this.as_ptr() as *mut std_latch;
        std_latch::count_down(LvalueRef::bind(this), n);
        std_latch::wait(LvalueRef::bind((this).cast_const()));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_counting_semaphore_1_ {
    mutex_: std_mutex,
    cond_: std_condition_variable,
    count_: isize,
}
impl std_counting_semaphore_1_ {
    pub unsafe fn constructor_1(this: *mut Self, mut desired: isize) {
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
            }
        });
        std_condition_variable::constructor_1(&raw mut (*this).cond_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cond_));
            }
        });
        (&raw mut (*this).count_).write(desired);
    }
    pub unsafe fn try_acquire_for_8_long_struct_std_ratio_1__1000_(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) -> bool {
        let this = this.as_ptr() as *mut std_counting_semaphore_1_;
        let time = time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000__;
        return {
            temporary!(__tmp_136: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(__tmp_136 = __cpp2rust_deadline_103(LvalueRef::bind(time),));
                std_counting_semaphore_1_::try_acquire_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_136 ) , )
            }
        };
    }
    pub unsafe fn try_acquire_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> bool {
        let this = this.as_ptr() as *mut std_counting_semaphore_1_;
        let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).mutex_))
        );
        'loop_: while ((*this).count_) == (0_isize) {
            if (   ( std_condition_variable::wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(&raw mut ( * this ) . cond_ ) , LvalueRef ::bind ( & mut lock ) , LvalueRef ::bind ( time ) , ) ) == ( std_cv_status_timeout )   ) && (   ( ( * this ) . count_ ) == ( 0_isize )   ) { return false ;
}
        }
        (*this).count_.prefix_dec();
        return true;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_counting_semaphore_4_ {
    mutex_: std_mutex,
    cond_: std_condition_variable,
    count_: isize,
}
impl std_counting_semaphore_4_ {
    pub unsafe fn constructor_1(this: *mut Self, mut desired: isize) {
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
            }
        });
        std_condition_variable::constructor_1(&raw mut (*this).cond_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cond_));
            }
        });
        (&raw mut (*this).count_).write(desired);
    }
    pub unsafe fn release(this: LvalueRef<Self>, mut n: isize) {
        let this = this.as_ptr() as *mut std_counting_semaphore_4_;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).count_ += n;
        std_condition_variable::notify_all(LvalueRef::bind(&raw mut (*this).cond_));
    }
    pub unsafe fn acquire(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_counting_semaphore_4_;
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).mutex_))
        );
        'loop_: while ((*this).count_) == (0_isize) {
            std_condition_variable::wait(
                LvalueRef::bind(&raw mut (*this).cond_),
                LvalueRef::bind(&mut lock),
            );
        }
        (*this).count_.prefix_dec();
    }
    pub unsafe fn try_acquire(this: LvalueRef<Self>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_counting_semaphore_4_;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if ((*this).count_) == (0_isize) {
            return false;
        }
        (*this).count_.prefix_dec();
        return true;
    }
}
pub unsafe fn fib_127(mut n: i32) -> i32 {
    return if (n) < (2) {
        n
    } else {
        (fib_127((n) - (1))) + (fib_127((n) - (2)))
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(f, std_future_int_, |f| {
        temporary!(__tmp_137: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_137 = 10);
            async_122(
                f,
                std_launch_async,
                Some(fib_127 as unsafe fn(i32) -> i32),
                RvalueRef::bind(&mut __tmp_137),
            )
        }
    });
    object!(
        g,
        std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |g| {
            temporary!(__tmp_138: FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,ParameterObject<Vec<libc::c_char> >,)> = ZeroInitialization::zero_init());
            temporary!(__tmp_140: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_138 = FnPtr::<
                        fn(*mut Vec<libc::c_char>, i32, ParameterObject<Vec<libc::c_char>>),
                    >::new(
                        |__return: *mut Vec<libc::c_char>,
                         mut a: i32,
                         s: ParameterObject<Vec<libc::c_char>>| {
                            unsafe {
                                let s = s.as_ptr() as *mut Vec<libc::c_char>;
                                __return .write ( { temporary!(__tmp_139: Vec<libc::c_char> = ZeroInitialization::zero_init());{let mut __s =  (  * s   ).clone() ; __s.append_chars(( *temporary!(__tmp_139 = i32::format_into( a  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() )   ).chars()); __s} } ) ;
                                return;
                            }
                        }
                    )
                );
                temporary!(__tmp_140 = 4);
                async_123(
                    g,
                    std_launch_deferred,
                    RvalueRef::bind(&mut __tmp_138),
                    RvalueRef::bind(&mut __tmp_140),
                    &std::mem::transmute(*b"x\0"),
                )
            }
        }
    );
    {
        temporary!(__tmp_145: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_144: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_146: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ({
                match ({
                    {
                        let mut __tmp_143 = { std_future_int_::get(LvalueRef::bind(&raw mut f)) };
                        (*libcc2rs::cout_unsafe()).put(__tmp_143);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream,)
                {
                    (__tmp_142,) => {
                        (  * __tmp_142   ).put(     (   { let __object = &raw const g . __base ; temporary!(__tmp_144, std_chrono_duration_long__std_ratio_1__1__::constructor_3_2(&raw mut __tmp_144, LvalueRef::bind(temporary!(__tmp_145 = 0 ) )) ); std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::wait_for_3_long_struct_std_ratio_1_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_144 ) , ) }   ) == ( std_future_status_deferred )      );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_141,) => {
                    (  * __tmp_141   ).put_str(&string_bytes( &(*temporary!(__tmp_146, std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(&raw mut g ) , &raw mut __tmp_146 , ) ) )  ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(p, std_promise_int_::constructor_1());
    object!(pf, std_future_int_, |pf| {
        std___cpp2rust_promise_int_::get_future(LvalueRef::bind(&raw mut p.__base), pf)
    });
    object!(t, std_thread, |t| {
        temporary!(__tmp_147: FnPtr<fn()> = ZeroInitialization::zero_init());
        std_thread::constructor_2_1(
            t,
            RvalueRef::bind(temporary!(
                __tmp_147 = lambda!(
                    {
                        let p: *mut std_promise_int_ = &mut p;
                    },
                    || {
                        {
                            temporary!(__tmp_148: i32 = ZeroInitialization::zero_init());
                            {
                                temporary!(__tmp_148 = 5);
                                std_promise_int_::set_value_8(
                                    LvalueRef::bind(&raw mut (*p)),
                                    RvalueRef::bind(&mut __tmp_148),
                                )
                            }
                        };
                    }
                )
            )),
        )
    });
    {
        match ({
            let mut __tmp_150 = { std_future_int_::get(LvalueRef::bind(&raw mut pf)) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_150);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_149,) => {
                (*__tmp_149).put(std___cpp2rust_future_int_::valid(LvalueRef::bind(
                    &raw const pf.__base,
                )));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    std_thread::join(LvalueRef::bind(&raw mut t));
    object!(e, std_future_int_, |e| {
        temporary!(__tmp_151: FnPtr<fn() -> i32 > = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_151 = FnPtr::<fn() -> i32>::new(|| -> i32 {
                    unsafe {
                        ::libcc2rs::throw_unsafe(
                            {
                                let __p: *mut std_runtime_error =
                                    Box::leak(Box::new(<std_runtime_error>::zero_init()));
                                std_runtime_error::constructor_2(__p, c"oops".as_ptr());
                                __p
                            },
                            "std::runtime_error",
                            [
                                ("St13runtime_error", |__p| Box::new(__p)),
                                ("St9exception", |__p| {
                                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
                                }),
                            ],
                        );
                        panic!("ub: non-void function does not return a value")
                    }
                })
            );
            async_126(e, RvalueRef::bind(&mut __tmp_151))
        }
    });
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        std_future_int_::get(LvalueRef::bind(&raw mut e));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let x: *const std_exception = __thrown;
                {
                    {
                        let mut __tmp_152 =
                            { std_exception::what_virtual(LvalueRef::bind(&raw const (*x))) };
                        (*libcc2rs::cout_unsafe()).put_c_str((__tmp_152) as *const libc::c_char);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(task, std_packaged_task_int__int__int__, |task| {
        temporary!(__tmp_153: FnPtr<fn(i32 ,i32 ,) -> i32 > = ZeroInitialization::zero_init());
        std_packaged_task_int__int__int__::constructor_2_1(
            task,
            RvalueRef::bind(temporary!(
                __tmp_153 = FnPtr::<fn(i32, i32) -> i32>::new(|mut a: i32, mut b: i32| -> i32 {
                    unsafe {
                        return (a) * (b);
                    }
                })
            )),
        )
    });
    object!(tf, std_future_int_, |tf| {
        std_packaged_task_int__int__int__::get_future(LvalueRef::bind(&raw mut task), tf)
    });
    object!(tt, std_thread, |tt| {
        temporary!(__tmp_154: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_155: i32 = ZeroInitialization::zero_init());
        std_thread::constructor_2_2(
            tt,
            RvalueRef::bind(&mut task),
            RvalueRef::bind(temporary!(__tmp_154 = 6)),
            RvalueRef::bind(temporary!(__tmp_155 = 7)),
        )
    });
    std_thread::join(LvalueRef::bind(&raw mut tt));
    {
        {
            let mut __tmp_156 = { std_future_int_::get(LvalueRef::bind(&raw mut tf)) };
            (*libcc2rs::cout_unsafe()).put(__tmp_156);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut broken: std_future_int_ = <std_future_int_>::default();
    let _dtor_broken = DestroyGuard::new(&raw mut broken);
    {
        object!(q, std_promise_int_::constructor_1());
        {
            temporary!(__tmp_157: std_future_int_ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_157,
                    std___cpp2rust_promise_int_::get_future(
                        LvalueRef::bind(&raw mut q.__base),
                        &raw mut __tmp_157,
                    )
                );
                assign!(broken = RvalueRef(__tmp_157))
            }
        };
    }
    match ::libcc2rs::catch::<()>(&["St12future_error"], || unsafe {
        std_future_int_::get(LvalueRef::bind(&raw mut broken));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_future_error>("St12future_error") {
                let x: *const std_future_error = __thrown;
                {
                    temporary!(__tmp_160: std_error_code = ZeroInitialization::zero_init());
                    {
                        match ({
                            {
                                let mut __tmp_159 = {
                                    std_logic_error::what_virtual(LvalueRef::bind(
                                        &raw const (*x).__base,
                                    ))
                                };
                                (*libcc2rs::cout_unsafe())
                                    .put_c_str((__tmp_159) as *const libc::c_char);
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                                &raw mut (*libcc2rs::cout_unsafe())
                            }
                        } as *mut Stream,)
                        {
                            (__tmp_158,) => {
                                (*__tmp_158).put({
                                    let _a: *const std_error_code =
                                        (std_future_error::code(LvalueRef::bind(&raw const (*x))))
                                            .as_ptr()
                                            as *const std_error_code;
                                    temporary!(
                                        __tmp_160,
                                        std_error_code::constructor_3_1(
                                            &raw mut __tmp_160,
                                            std_future_errc_broken_promise
                                        )
                                    );
                                    operator_eq_84(
                                        LvalueRef::bind(_a),
                                        LvalueRef::bind(&mut __tmp_160),
                                    )
                                });
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                        }
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(v, std_promise_void_::constructor_1());
    object!(sf, std_shared_future_void_, |sf| {
        temporary!(__tmp_161: std_future_void_ = ZeroInitialization::zero_init());
        std_future_void_::share(
            LvalueRef::bind(
                &mut (*(temporary!(
                    __tmp_161,
                    std___cpp2rust_promise_void_::get_future(
                        LvalueRef::bind(&raw mut v.__base),
                        &raw mut __tmp_161,
                    )
                ))),
            ),
            sf,
        )
    });
    object!(done, std_latch::constructor_1(3_isize));
    object!(n, std_atomic_int_::constructor_2(0));
    object!(js, CxxVector<std_jthread>, |js| Constructor::construct(
        js,
        ()
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (3) {
            'for_body: {
                {
                    temporary!(__tmp_162: FnPtr<fn()> = ZeroInitialization::zero_init());
                    &mut *CxxVector::emplace_back(
                        (&mut js).bind_lvalue(),
                        (<RvalueRef<FnPtr<fn()>>>::bind(temporary!(
                            __tmp_162 = lambda!(
                                {
                                    #[copy_constructor(std_shared_future_void_::constructor_4)] #[move_constructor(std_shared_future_void_::constructor_5)] let sf : std_shared_future_void_ = { let mut __v: std_shared_future_void_  = ZeroInitialization::zero_init(); std_shared_future_void_::constructor_4(&raw mut __v, LvalueRef::bind(& sf )) ;
__v } ;
                                    let n: *mut std_atomic_int_ = &mut n;
                                    let done: *mut std_latch = &mut done;
                                },
                                || {
                                    std___cpp2rust_future_void_::wait(LvalueRef::bind(
                                        &raw const sf.__base,
                                    ));
                                    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ :: operator_add_assign ( LvalueRef::bind(&raw const ( * n ) . __base ) , 1 , ) ;
                                    std_latch::count_down(
                                        LvalueRef::bind(&raw mut (*done)),
                                        1_isize,
                                    );
                                }
                            )
                        )),),
                    )
                };
            }
            i.postfix_inc();
        }
    }
    std_promise_void_::set_value(LvalueRef::bind(&raw mut v));
    std_latch::wait(LvalueRef::bind(&raw const done));
    {
        {
            let mut __tmp_163 = {
                std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::to_i32(
                    LvalueRef::bind(&raw const n.__base.__base),
                )
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_163);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    CxxVector::clear((&mut js).bind_lvalue());
    let mut phases: i32 = 0;
    object!(
        b,
        std_barrier__lambda_at_std_future_cpp_68_21__::constructor_1(
            3_isize,
            lambda!(
                {
                    let phases: *mut i32 = &mut phases;
                },
                || {
                    (*phases).postfix_inc();
                }
            )
        )
    );
    {
        object!(k, CxxVector<std_jthread>, |k| Constructor::construct(k, ()));
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (3) {
                'for_body: {
                    &mut *CxxVector::emplace_back(
                        (&mut k).bind_lvalue(),
                        (
                            <RvalueRef<FnPtr<fn()>>>::bind(
                                &mut (lambda!(
                                    {
                                        let b: *mut std_barrier__lambda_at_std_future_cpp_68_21__ =
                                            &mut b;
                                    },
                                    || {
                                        {
                                            let mut j: i32 = 0;
                                            'loop_: while (j) < (4) {
                                                'for_body: {
                                                    std_barrier__lambda_at_std_future_cpp_68_21__::arrive_and_wait ( LvalueRef::bind(&raw mut ( * b ) ) , ) ;
                                                }
                                                j.postfix_inc();
                                            }
                                        }
                                    }
                                )),
                            ),
                            OverloadMarker::<1>,
                        ),
                    );
                }
                i.postfix_inc();
            }
        }
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put(phases);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(s, std_counting_semaphore_4_::constructor_1(2_isize));
    std_counting_semaphore_4_::acquire(LvalueRef::bind(&raw mut s));
    {
        match ({
            let mut __tmp_165 =
                { std_counting_semaphore_4_::try_acquire(LvalueRef::bind(&raw mut s)) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_165);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_164,) => {
                (*__tmp_164).put(std_counting_semaphore_4_::try_acquire(LvalueRef::bind(
                    &raw mut s,
                )));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    std_counting_semaphore_4_::release(LvalueRef::bind(&raw mut s), 2_isize);
    object!(bs, std_counting_semaphore_1_::constructor_1(0_isize));
    {
        temporary!(__tmp_168: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_167: std_chrono_duration_long__std_ratio_1__1000__ = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_166 = {
                    {
                        let __object = &raw mut bs;
                        temporary!(
                            __tmp_167,
                            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_2(
                                &raw mut __tmp_167,
                                LvalueRef::bind(temporary!(__tmp_168 = 2))
                            )
                        );
                        std_counting_semaphore_1_::try_acquire_for_8_long_struct_std_ratio_1__1000_(
                            LvalueRef::bind(__object),
                            LvalueRef::bind(&mut __tmp_167),
                        )
                    }
                };
                (*libcc2rs::cout_unsafe()).put(__tmp_166);
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(loops, std_atomic_int_::constructor_2(0));
    {
        object!(j, std_jthread, |j| {
            temporary!(__tmp_169: FnPtr<fn(ParameterObject<std_stop_token >,)> = ZeroInitialization::zero_init());
            std_jthread::constructor_2_3(
                j,
                RvalueRef::bind(temporary!(
                    __tmp_169 = lambda!(
                        {
                            let loops: *mut std_atomic_int_ = &mut loops;
                        },
                        |st: ParameterObject<std_stop_token>| {
                            let st = st.as_ptr() as *mut std_stop_token;
                            object!(
                                cb,
                                std_stop_callback__lambda_at_std_future_cpp_87_33__,
                                |cb| {
                                    temporary!(__tmp_170: FnPtr<fn()> = ZeroInitialization::zero_init());
                                    std_stop_callback__lambda_at_std_future_cpp_87_33__::constructor_1_1(cb, LvalueRef::bind(st ), RvalueRef::bind(temporary!(__tmp_170 = FnPtr::<fn()>::new ( | | { unsafe { {( *libcc2rs::cout_unsafe()  ).put_c_str((c"stop\n" .as_ptr() ) as *const libc::c_char);} ;
} } ) ) ))
                                }
                            );
                            'loop_: while !(std_stop_token::stop_requested(LvalueRef::bind(
                                &raw const (*st),
                            ))) {
                                std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ :: operator_post_inc_8 ( LvalueRef::bind(&raw const ( * loops ) . __base ) , 0 , ) ;
                                yield_110();
                            }
                        }
                    )
                )),
            )
        });
        'loop_: while (std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::to_i32(
            LvalueRef::bind(&raw const loops.__base.__base),
        )) < (3)
        {
            yield_110();
        }
    }
    {
        {
            let mut __tmp_171 = {
                (std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::to_i32(
                    LvalueRef::bind(&raw const loops.__base.__base),
                )) >= (3)
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_171);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(data, CxxVector<i32>, |data| Constructor::construct(
        data,
        (1000_usize,)
    ));
    {
        temporary!(__tmp_172: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_173: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_172 = (data).begin());
            temporary!(__tmp_173 = (data).end());
            iota_128(
                ParameterObject::bind(&mut __tmp_172),
                ParameterObject::bind(&mut __tmp_173),
                1,
            )
        }
    };
    object!(
        fs,
        CxxVector<std_future_long_>,
        |fs| Constructor::construct(fs, ())
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                {
                    temporary!(__tmp_175: FnPtr<fn() -> i64 > = ZeroInitialization::zero_init());
                    temporary!(__tmp_174: std_future_long_ = ZeroInitialization::zero_init());
                    CxxVector::push_back((& mut fs ).bind_lvalue(), (temporary!(__tmp_174,   { temporary!(__tmp_175 = lambda! ( { let data : *mut CxxVector<i32> = & mut data ;
let i : i32 = i ;
} , | | -> i64 { return { temporary!(__tmp_176: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_177: RandomAccessIterator<i32> = ZeroInitialization::zero_init());  { temporary!(__tmp_176, Addition::addition( &raw mut __tmp_176 , (& mut ((  * data   ).begin() )).bind_lvalue_const(), (&(  (   ( i ) * ( 250 )   ) as isize   )).bind_lvalue_const()) ); temporary!(__tmp_177, Addition::addition( &raw mut __tmp_177 , (& mut ((  * data   ).begin() )).bind_lvalue_const(), (&(  (   (     ( i ) + ( 1 )     ) * ( 250 )   ) as isize   )).bind_lvalue_const()) ); accumulate_129 ( ParameterObject::bind(& mut __tmp_176) , ParameterObject::bind(& mut __tmp_177) , 0_i64 , ) }   } ;
} ) ); async_124 ( &raw mut __tmp_174 , std_launch_async , RvalueRef ::bind ( & mut __tmp_175 ) , ) }   )).bind_rvalue())
                };
            }
            i.postfix_inc();
        }
    }
    let mut sum: i64 = 0_i64;
    {
        let mut __begin1: RandomAccessIterator<std_future_long_> = (fs).begin();
        let mut __end1: RandomAccessIterator<std_future_long_> = (fs).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut std_future_long_ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_future_long_));
            sum += std_future_long_::get(LvalueRef::bind(&raw mut (*x)));
        }
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put(sum);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut r: i32 = 3;
    object!(rp, std_promise_int_ref_::constructor_1());
    std_promise_int_ref_::set_value(LvalueRef::bind(&raw mut rp), LvalueRef::bind(&mut r));
    {
        temporary!(__tmp_178: std_future_int_ref_ = ZeroInitialization::zero_init());
        (*((std_future_int_ref_::get(LvalueRef::bind(
            &mut (*(temporary!(
                __tmp_178,
                std___cpp2rust_promise_int_ref_::get_future(
                    LvalueRef::bind(&raw mut rp.__base),
                    &raw mut __tmp_178,
                )
            ))),
        )))
        .as_ptr() as *mut i32)) = 9
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put(r);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn accumulate_129(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i64,
) -> i64 {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            init = (init)
                + ((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
                    as i64);
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return init;
}
pub unsafe fn iota_128(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut value: i32,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)) =
                value;
            value.prefix_inc();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn make_exception_ptr_116(object: ParameterObject<std_future_error>) -> ExceptionPtr {
    let object = object.as_ptr() as *mut std_future_error;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_future_error =
                    Box::leak(Box::new(<std_future_error>::zero_init()));
                std_future_error::constructor_3(__p, LvalueRef::bind(object));
                __p
            },
            "std::future_error",
            [
                ("St12future_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            return libcc2rs::current_exception();
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn throwing___throw_bad_alloc_130() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_alloc = Box::leak(Box::new(<std_bad_alloc>::zero_init()));
            std_bad_alloc::constructor_1(__p);
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing_allocator_allocate_131(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
            as usize)
    {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_array_new_length =
                    Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                std_bad_array_new_length::constructor_1(__p);
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_bad_alloc)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize)
    {
        throwing___throw_bad_alloc_130();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_132(
    self_: LvalueRef<CxxAllocator<std_future_long_>>,
    mut n: usize,
) -> *mut std_future_long_ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_future_long_>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<std_future_long_>() as u64) as usize)
    {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_array_new_length =
                    Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                std_bad_array_new_length::constructor_1(__p);
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_bad_alloc)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
    if (n)
        > ((((1_usize) << (47)) as u64)
            .wrapping_div(::std::mem::size_of::<std_future_long_>() as u64) as usize)
    {
        throwing___throw_bad_alloc_130();
    }
    return <CxxAllocator<std_future_long_> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_133(
    self_: LvalueRef<CxxAllocator<std_jthread>>,
    mut n: usize,
) -> *mut std_jthread {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_jthread>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<std_jthread>() as u64) as usize)
    {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_array_new_length =
                    Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                std_bad_array_new_length::constructor_1(__p);
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_bad_alloc)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<std_jthread>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_130();
    }
    return <CxxAllocator<std_jthread> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<FnPtr<fn()>>,), OrphanRuleMarker>
    for std_jthread
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<FnPtr<fn()>>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut FnPtr<fn()>;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_jthread::constructor_2_1(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (RvalueRef<FnPtr<fn()>>, OverloadMarker<1>),
        OrphanRuleMarker,
    > for std_jthread
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<FnPtr<fn()>>, OverloadMarker<1>),
    ) {
        let (args, _) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut FnPtr<fn()>;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_jthread::constructor_2_2(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_jthread {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_jthread::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_future_long_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_future_long_::constructor_3(__return, RvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std___cpp2rust_stop_state_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std___cpp2rust_future_state_void__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std___cpp2rust_future_state_int__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std___cpp2rust_future_state_long__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std___cpp2rust_future_state_int_ref__ {
    __empty: EmptyObject,
}
impl MoveAssignable for std_future_int_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_future_int_ref_::move_assign is never defined")
    }
}
impl MoveAssignable for std_future_long_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_future_long_::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_promise_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_promise_int_::move_assign is never defined")
    }
}
impl MoveAssignable for std_promise_int_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_promise_int_ref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__const_char_ptr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__const_char_ptr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__const_char_ptr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__const_char_ptr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::copy_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_stop_token_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_stop_token_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std_stop_token_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_stop_token_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_mutex_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_long__std_default_delete_long__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_long__std_default_delete_long__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___::move_assign is never defined") } }
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut num_0);
    libcc2rs::LazyStatic::get(&raw mut den_2);
    libcc2rs::LazyStatic::get(&raw mut num_4);
    libcc2rs::LazyStatic::get(&raw mut den_5);
    libcc2rs::LazyStatic::get(&raw mut num_6);
    libcc2rs::LazyStatic::get(&raw mut den_7);
    libcc2rs::LazyStatic::get(&raw mut num_8);
    libcc2rs::LazyStatic::get(&raw mut den_9);
    libcc2rs::LazyStatic::get(&raw mut is_steady_26);
    libcc2rs::LazyStatic::get(&raw mut is_steady_27);
    libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_72);
    libcc2rs::LazyStatic::get(&raw mut nostopstate_111);
}
