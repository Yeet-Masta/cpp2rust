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
        (&raw mut (*this).count_).write({ temporary!(__tmp_0: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = duration_cast_6 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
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
    pub unsafe fn min() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        return {
            temporary!(__tmp_1: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_1 = std_chrono_duration_values_long_::min()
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
pub struct std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d =  d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__  ; (&raw mut (*this).since_epoch_).write(  * d   ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this =  this.as_ptr() as *const std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ; return ( * this ) . since_epoch_ ;
} pub unsafe fn min ( ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { return { temporary!(__tmp_2: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());{ let mut __v: std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init(); std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_2 = std_chrono_duration_long__std_ratio_1__1000000000__::min ( ) ) )) ;
__v } } ;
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
    pub unsafe fn min() -> i64 {
        return -9223372036854775808 as i64;
    }
}
pub unsafe fn duration_cast_7(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_3: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_3 = if (1000000000 as i64) == (1_i64) {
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
pub unsafe fn duration_cast_6(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_4: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_4 = if (1 as i64) == (1_i64) {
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
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
pub unsafe fn operator_add_8(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_6: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_5 =   ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_6, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_6, LvalueRef::bind(a )) ) ) ) ) , ) ) + ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_7 =   * b   ) ) ) ) , ) )   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_9(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_9: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_10: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_8: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_8 =   ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_9 =   * a   ) ) ) ) , ) ) - ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_10, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_10, LvalueRef::bind(b )) ) ) ) ) , ) )   ) )) ;
            __v
        }
    };
}
pub unsafe fn __read_clock_10(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let mut time: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime(id, &mut time as *mut ::libc::timespec);
    return {
        temporary!(__tmp_11: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_11 = ((time.tv_sec as i64) * (1000000000_i64)) + (time.tv_nsec)
                )),
            );
            __v
        }
    };
}
pub static mut is_steady_11: std::cell::LazyCell<bool> =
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
            temporary!(__tmp_12: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_12 = __read_clock_10 ( libc::CLOCK_REALTIME , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        return {
            temporary!(__tmp_14: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_13: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_13 = {
                        temporary!(__tmp_14 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) );
                        duration_cast_7(LvalueRef::bind(&mut __tmp_14))
                    }
                ))),
            )) as ::libc::time_t
        };
    }    pub unsafe fn from_time_t ( mut t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_16: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_15: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_15, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_15, LvalueRef::bind(temporary!(__tmp_16, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_16, LvalueRef::bind(& *(&raw const t ).cast::<i64>() )) ) )) ) )) ;
                __v
            }
        };
    }
}
pub static mut is_steady_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_filesystem___file_clock {
    __empty: EmptyObject,
}
impl std_filesystem___file_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_17: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_17 = std_chrono_system_clock::now());
                std_filesystem___file_clock::from_sys_2_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef ::bind ( & mut __tmp_17 ) , )
            }
        };
    }    pub unsafe fn from_sys_2_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        return {
            temporary!(__tmp_19: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_21: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_20: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_18: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_18 =   { temporary!(__tmp_19 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); temporary!(__tmp_20, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_20, LvalueRef::bind(temporary!(__tmp_21 = 6437664000_i64 ) )) ); operator_sub_9 ( LvalueRef ::bind ( & mut __tmp_19 ) , LvalueRef ::bind ( & mut __tmp_20 ) , ) }   ) )) ;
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
pub struct std_hash_std_basic_string_char__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_filesystem_path_ {
    __empty: EmptyObject,
}
impl std_hash_std_filesystem_path_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_hash_std_filesystem_path_;
        let p = p.as_ptr() as *const std_filesystem_path;
        return hash_value_13(LvalueRef::bind(p));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_filesystem_path_ {
    __empty: EmptyObject,
}
impl std_equal_to_std_filesystem_path_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_filesystem_path>>,
        b: LvalueRef<Const<std_filesystem_path>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_std_filesystem_path_;
        let a = a.as_ptr() as *const std_filesystem_path;
        let b = b.as_ptr() as *const std_filesystem_path;
        return {
            let _a: *const std_filesystem_path = a;
            operator_eq_14(LvalueRef::bind(_a), LvalueRef::bind(b))
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_filesystem_path_ {
    __empty: EmptyObject,
}
impl std_less_std_filesystem_path_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_filesystem_path>>,
        b: LvalueRef<Const<std_filesystem_path>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_filesystem_path_;
        let a = a.as_ptr() as *const std_filesystem_path;
        let b = b.as_ptr() as *const std_filesystem_path;
        return {
            let _a: *const std_filesystem_path = a;
            operator_lt_15(LvalueRef::bind(_a), LvalueRef::bind(b))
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
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0);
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    base_: *const i32,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char16_t_ptr_ {
    base_: *const u16,
}
impl std_reverse_iterator_const_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = *const u16;
    type Reference = LvalueRef<Const<u16>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char32_t_ptr_ {
    base_: *const u32,
}
impl std_reverse_iterator_const_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = *const u32;
    type Reference = LvalueRef<Const<u32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    base_: *mut i32,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_char16_t_ptr_ {
    base_: *mut u16,
}
impl std_reverse_iterator_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = *mut u16;
    type Reference = LvalueRef<u16>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_char32_t_ptr_ {
    base_: *mut u32,
}
impl std_reverse_iterator_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = *mut u32;
    type Reference = LvalueRef<u32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_filesystem_path__true__ {
    base_: std___cpp2rust_tree_iterator_std_filesystem_path__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_filesystem_path__true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_filesystem_path__true__
{
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = *const std_filesystem_path;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: LvalueRef<Const<std_filesystem_path>>,
) -> *mut std___cpp2rust_tree_node_std_filesystem_path_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    let args = args.as_ptr() as *const std_filesystem_path;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_filesystem_path_ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_filesystem_path_>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_filesystem_path_::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: LvalueRef<Const<std_filesystem_path>>,
) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    let args = args.as_ptr() as *const std_filesystem_path;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_filesystem_path_ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_filesystem_path_>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_filesystem_path_::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_18(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: RvalueRef<std_filesystem_path>,
) -> *mut std___cpp2rust_tree_node_std_filesystem_path_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    let args = args.as_ptr() as *mut std_filesystem_path;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_filesystem_path_ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_filesystem_path_>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_filesystem_path_::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_19(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: LvalueRef<std_filesystem_path>,
) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    let args = args.as_ptr() as *mut std_filesystem_path;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_filesystem_path_ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_filesystem_path_>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_filesystem_path_::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_20(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: RvalueRef<std_filesystem_path>,
) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    let args = args.as_ptr() as *mut std_filesystem_path;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_filesystem_path_ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_filesystem_path_>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_filesystem_path_::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_21(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    mut object: *mut std___cpp2rust_tree_node_std_filesystem_path_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>;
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
pub unsafe fn __cpp2rust_delete_22(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    mut object: *mut std___cpp2rust_hash_node_std_filesystem_path_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>;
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
pub unsafe fn __cpp2rust_copied_23(
    __return: *mut CxxAllocator<std_filesystem_path>,
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_24(
    a: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    b: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    let b = b.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_25(
    a: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    b: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    let b = b.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_26(
    allocator: LvalueRef<CxxAllocator<std_filesystem_path>>,
    other: LvalueRef<CxxAllocator<std_filesystem_path>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_filesystem_path>;
    let other = other.as_ptr() as *mut CxxAllocator<std_filesystem_path>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<CxxAllocator<std_filesystem_path>>,
    other: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_filesystem_path>;
    let other = other.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_filesystem_path_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_std_filesystem_path_ {
    pub unsafe fn key(
        value: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let value = value.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_filesystem_path_,
    pub __allocator_: *mut CxxAllocator<std_filesystem_path>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__  ; let mut node : *mut std___cpp2rust_tree_node_std_filesystem_path_ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<std_filesystem_path> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<std_filesystem_path>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_filesystem_path_  = ( * this ) . __node_ ; __cpp2rust_delete_21 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__
{
    pub __node_: *mut std___cpp2rust_hash_node_std_filesystem_path_,
    pub __allocator_: *mut CxxAllocator<std_filesystem_path>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__  ; let mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<std_filesystem_path> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<std_filesystem_path>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_filesystem_path_  = ( * this ) . __node_ ; __cpp2rust_delete_22 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { pub position : std___cpp2rust_tree_iterator_std_filesystem_path__true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { position : <std___cpp2rust_tree_iterator_std_filesystem_path__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { pub position : std___cpp2rust_hash_iterator_std_filesystem_path__true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { position : <std___cpp2rust_hash_iterator_std_filesystem_path__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_link {
    pub next: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<std_filesystem_path>>) {
        let args = args.as_ptr() as *const std_filesystem_path;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<std_filesystem_path>) {
        let args = args.as_ptr() as *mut std_filesystem_path;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<std_filesystem_path>) {
        let args = args.as_ptr() as *mut std_filesystem_path;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        std_filesystem_path::constructor_3(&raw mut (*this).value, RvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_hash_node_std_filesystem_path_ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: std_filesystem_path,
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_filesystem_path_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_hash_node_std_filesystem_path_;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        std_filesystem_path::constructor_3(
            &raw mut (*this).value,
            RvalueRef::bind(&mut (*_a0).value),
        );
    }
}
pub unsafe fn __cpp2rust_next_bucket_count_29(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_30))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_31))[(first).wrapping_add(half)]
            as usize)
            < (n)
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if (first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_31))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std___cpp2rust_hash_iterator_std_filesystem_path__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_filesystem_path_,
                __base
            ) as *mut std___cpp2rust_hash_node_std_filesystem_path_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_filesystem_path__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_filesystem_path__true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_filesystem_path__true_;
        let mut old: std___cpp2rust_hash_iterator_std_filesystem_path__true_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = *const std_filesystem_path;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_ne_32(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_filesystem_path__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_filesystem_path__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_filesystem_path__true_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_filesystem_path__true_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_filesystem_path__true_ {
    pub __base: std___cpp2rust_hash_iterator_std_filesystem_path__true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_filesystem_path__true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_filesystem_path__true_ {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = *const std_filesystem_path;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_filesystem_path_,
    equal_: std_equal_to_std_filesystem_path_,
    allocator_: CxxAllocator<std_filesystem_path>,
}
impl std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<std_filesystem_path> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_filesystem_path_ >>, equal: LvalueRef<Const<std_equal_to_std_filesystem_path_ >>, allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path> >>, ) { let values =  values.as_ptr() as *mut CxxInitializerList<std_filesystem_path>  ; let hash =  hash.as_ptr() as *const std_hash_std_filesystem_path_  ; let equal =  equal.as_ptr() as *const std_equal_to_std_filesystem_path_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let _first: *const std_filesystem_path  = (  * values   ).begin() ; let _last: *const std_filesystem_path  = (  * values   ).end() ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_all_80_const_class_std_filesystem_path_ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_23 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_41 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_filesystem_path__true_, bool) , value: LvalueRef<Const<std_filesystem_path >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let value =  value.as_ptr() as *const std_filesystem_path  ; { let mut code : usize = std_hash_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_filesystem_path   ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__find_91_class_std_filesystem_path ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_filesystem_path   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_filesystem_path_  = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_const_class_std_filesystem_path_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let key =  key.as_ptr() as *const std_filesystem_path  ; return std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__count_90_class_std_filesystem_path ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; __cpp2rust_delete_22 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; if   { let _a: *const CxxAllocator<std_filesystem_path>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_filesystem_path>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_24 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_filesystem_path__true_ = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_22: std___cpp2rust_hash_iterator_std_filesystem_path__true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_filesystem_path__true_  = & position ; temporary!(__tmp_22 = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_32 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_22 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_filesystem_path__true_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_filesystem_path_  = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_class_std_filesystem_path ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_hash_iterator_std_filesystem_path__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const std_filesystem_path ) )  as *mut std_filesystem_path) ) ) , ) ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_filesystem_path__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<std_filesystem_path >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_filesystem_path_, __base) as *const std___cpp2rust_hash_node_std_filesystem_path_ ) ) . value ) , ) ).as_ptr() as *const std_filesystem_path   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_filesystem_path_, __base) as *const std___cpp2rust_hash_node_std_filesystem_path_ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let mut count : usize = __cpp2rust_next_bucket_count_29 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if (   ( ( * this ) . next_resize_ ) == ( 0_usize )   ) && (   ( size ) < ( 11_usize )   ) { size = 11_usize ;
} let mut needed : f64 =   (   size as f64   ) / (   ( * this ) . max_load_factor_ as f64   )   ;
;
;
if   ( needed ) >= (   ( * this ) . bucket_count_ as f64   )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) )   { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_filesystem_path__true_, bool) , mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let mut code : usize = std_hash_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_filesystem_path   ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_filesystem_path_ = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__find_91_class_std_filesystem_path ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_filesystem_path   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_filesystem_path_, __base) as *mut std___cpp2rust_hash_node_std_filesystem_path_   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_class_std_filesystem_path_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_filesystem_path_, __base) as *mut std___cpp2rust_hash_node_std_filesystem_path_ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_filesystem_path_, __base) as *mut std___cpp2rust_hash_node_std_filesystem_path_ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_77_const_class_std_filesystem_path_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_filesystem_path >>, ) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let args =  args.as_ptr() as *const std_filesystem_path  ; return __cpp2rust_new_node_17 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_class_std_filesystem_path_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_filesystem_path >, ) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let args =  args.as_ptr() as *mut std_filesystem_path  ; return __cpp2rust_new_node_19 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_filesystem_path >, ) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let args =  args.as_ptr() as *mut std_filesystem_path  ; return __cpp2rust_new_node_20 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_80_const_class_std_filesystem_path_ptr ( this: LvalueRef<Self> , mut first : *const std_filesystem_path , mut last : *const std_filesystem_path , mut buckets : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; { } ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(__object) , _count , ) } ) ;
'loop_: while   ( first ) != ( last )   { { let mut __v: (std___cpp2rust_hash_iterator_std_filesystem_path__true_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::insert_41 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __count_90_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let key =  key.as_ptr() as *const std_filesystem_path  ; let mut link : *mut std___cpp2rust_hash_link =  base_ptr!(  { let __object = this ; let _key: *const std_filesystem_path  = key ; let _code: usize  = std_hash_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( key ) , ) ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__find_91_class_std_filesystem_path ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   , __base) as *mut std___cpp2rust_hash_link   ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_filesystem_path   ) , ) ) { count .prefix_inc() ;
link = ( * link ) . next ;
} return count ;
} unsafe fn __find_91_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let key =  key.as_ptr() as *const std_filesystem_path  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ =  derived_ptr!(link , std___cpp2rust_hash_node_std_filesystem_path_, __base) as *mut std___cpp2rust_hash_node_std_filesystem_path_   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_filesystem_path   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<std_filesystem_path>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<std_filesystem_path>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<std_filesystem_path>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_filesystem_path>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_25 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<std_filesystem_path>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<std_filesystem_path>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_30: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_31: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
    [
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_23: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_23 = 0 as libc::c_char);
                char_traits_eq_34(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_23),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    data_: *const i32,
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const i32, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).data_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    data_: *const u16,
    size_: usize,
}
impl std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const u16, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const u16) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char16_t__std_char_traits_char16_t__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =
            this.as_ptr() as *const std_basic_string_view_char16_t__std_char_traits_char16_t__;
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<u16>> {
        let this =
            this.as_ptr() as *const std_basic_string_view_char16_t__std_char_traits_char16_t__;
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    unsafe fn __length(mut chars: *const u16) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_24: u16 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_24 = 0_u16);
                char_traits_eq_37(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_24),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    data_: *const u32,
    size_: usize,
}
impl std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const u32, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const u32) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char32_t__std_char_traits_char32_t__::__length(chars));
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =
            this.as_ptr() as *const std_basic_string_view_char32_t__std_char_traits_char32_t__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =
            this.as_ptr() as *const std_basic_string_view_char32_t__std_char_traits_char32_t__;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    unsafe fn __length(mut chars: *const u32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_25: u32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_25 = 0_u32);
                char_traits_eq_39(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_25),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_2(
        this: *mut Self,
        mut first: *const u32,
        mut last: *const u32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char32_t_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_14_3(
        this: *mut Self,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let chars =
            chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( chars ) , ) ;
    }
}
pub static mut npos_40: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_41 = usize;
pub const anon_41___local: anon_41 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    data_: *mut i32,
    size_: usize,
    capacity_: usize,
    empty_: i32,
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let other = other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const i32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        {
            let __object = this;
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        };
    }
    pub unsafe fn begin_24(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn begin_25(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_26(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if ((*this).capacity_) > (anon_41___local as usize) {
            (*this).capacity_
        } else {
            anon_41___local as usize
        };
    }
    pub unsafe fn operator_index_49(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind ( & ( * std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ) ) ;
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut i32 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            };
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const i32
        };
    }
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_26: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_26 = 0_i32);
                char_traits_eq_42(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_26),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut i32, mut from: *const i32, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*to.offset((i) as isize)) = *from.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            &mut (*this).empty_ as *mut i32
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_i32;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut i32, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<i32>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if   ( n ) > ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_41___local as usize))
        {
            ( 2_usize ) . wrapping_mul ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this ) , ) )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut capacity : usize = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        {
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut i32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut moved: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                n,
            );
        {
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   ( * first ) as i32   , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58(
                LvalueRef::bind(this),
                LvalueRef::bind(&chars),
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
    }
    pub unsafe fn append_61_const_char32_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const u32,
        mut last: *const u32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   ( * first ) as i32   , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58(
                LvalueRef::bind(this),
                LvalueRef::bind(&chars),
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
    }
    pub unsafe fn append_63_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let chars =
            chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        let mut view: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = *chars;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(&raw const view ) , ) ; let _n: usize  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(&raw const view ) , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub static mut npos_43: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_44 = usize;
pub const anon_44___local: anon_44 = 7;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    data_: *mut u16,
    size_: usize,
    capacity_: usize,
    empty_: u16,
    allocator_: CxxAllocator<u16>,
}
impl std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u16>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let other = other.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(Default::default());
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const u16,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u16>;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn to_std_basic_string_view_char16_t__std_char_traits_char16_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char16_t__std_char_traits_char16_t__ {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return {
            let mut __v: std_basic_string_view_char16_t__std_char_traits_char16_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_3(&raw mut __v, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return if ((*this).capacity_) > (anon_44___local as usize) {
            (*this).capacity_
        } else {
            anon_44___local as usize
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const u16,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut u16 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__grow ( LvalueRef::bind(this ) , _n , )
            };
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: u16) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const u16
        };
    }
    unsafe fn __copy(mut to: *mut u16, mut from: *const u16, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*to.offset((i) as isize)) = *from.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_u16;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut u16 {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u16)
                    .collect::<Box<[u16]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut u16, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u16>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        if   ( n ) > ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if (   ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) )   ) && (   ( n ) > (   anon_44___local as usize   )   ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut u16 {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        let mut capacity : usize = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown : *mut u16 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        {
            let _from: *const u16 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut u16 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        let mut moved : *mut u16 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this ) , n , ) ;
        {
            let _from: *const u16 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut u16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
}
impl Destructible
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        {
            let _allocated: *mut u16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: *const i32,
        mut last: *const i32,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_45: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_46 = usize;
pub const anon_46___local: anon_46 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    data_: *mut u32,
    size_: usize,
    capacity_: usize,
    empty_: u32,
    allocator_: CxxAllocator<u32>,
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u32);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u32);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const u32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn to_std_basic_string_view_char32_t__std_char_traits_char32_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char32_t__std_char_traits_char32_t__ {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return {
            let mut __v: std_basic_string_view_char32_t__std_char_traits_char32_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_3(&raw mut __v, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return if ((*this).capacity_) > (anon_46___local as usize) {
            (*this).capacity_
        } else {
            anon_46___local as usize
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const u32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut u32 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__grow ( LvalueRef::bind(this ) , _n , )
            };
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        let other =  other.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__   ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: u32) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const u32
        };
    }
    unsafe fn __copy(mut to: *mut u32, mut from: *const u32, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*to.offset((i) as isize)) = *from.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_u32;
        }
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut u32 {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u32)
                    .collect::<Box<[u32]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut u32, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u32>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        if   ( n ) > ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if (   ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) )   ) && (   ( n ) > (   anon_46___local as usize   )   ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut u32 {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        let mut capacity : usize = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown : *mut u32 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        {
            let _from: *const u32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut u32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        let mut moved : *mut u32 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this ) , n , ) ;
        {
            let _from: *const u32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut u32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn append_61_const_wchar_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        object!(chars, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   ( * first ) as u32   , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind (  (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & chars ) , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__   ) ;
    }
}
impl Destructible
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        {
            let _allocated: *mut u32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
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
#[derive(TypeTraits, CppRecord, Destructible)]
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
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) != (other);
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) < (other);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
            LvalueRef::bind((generic_category_47()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_47()).as_ptr() as *const std_error_category),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
            LvalueRef::bind((system_category_48()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_48()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn make_error_code_49(mut e: std_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            e as i32,
            LvalueRef::bind((generic_category_47()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
pub unsafe fn operator_eq_50(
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
            temporary!(__tmp_27: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_27 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_50(LvalueRef::bind(&mut __tmp_27), LvalueRef::bind(condition))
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
#[derive(TypeTraits, CppRecord, Destructible)]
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
            let mut __tmp_28 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_28,
                (0..).take_while(|&i| *(__tmp_28).add(i) != 0).count() + 1,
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
#[derive(TypeTraits, CppRecord, Destructible)]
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
            let mut __tmp_29 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_29,
                (0..).take_while(|&i| *(__tmp_29).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_47()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_47() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_51);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_51)).__base);
}
pub unsafe fn system_category_48() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_52);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_52)).__base);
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
            temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_30,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_30,)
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
            temporary!(__tmp_32: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_31 = {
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
                                __tmp_32,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_32,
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
            temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_33 = std::slice::from_raw_parts(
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
            temporary!(__tmp_34: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_34 = std::slice::from_raw_parts(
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
static mut category_51: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_51),
                ))
            });
            __static
        }
    });
static mut category_52: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_52),
                ))
            });
            __static
        }
    });
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
        (&raw mut (*this).pointer_).write(((*other).pointer_).cast_const());
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pointer_: *const std_filesystem_filesystem_error___state,
    block_: *mut std___control_block,
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_const_std_filesystem_filesystem_error___state_>>,
    ) {
        let other =
            other.as_ptr() as *const std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_const_std_filesystem_filesystem_error___state_>,
    ) {
        let this =
            this.as_ptr() as *mut std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        let other =
            other.as_ptr() as *mut std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *const std_filesystem_filesystem_error___state {
        let this =
            this.as_ptr() as *const std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        return (*this).pointer_;
    }
}
impl Destructible for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_const_std_filesystem_filesystem_error___state_>>,
    ) -> LvalueRef<std_shared_ptr_const_std_filesystem_filesystem_error___state_> {
        let this =
            this.as_ptr() as *mut std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        let other =
            other.as_ptr() as *const std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        {
            temporary!(__tmp_35: std_shared_ptr_const_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_35, std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_9(&raw mut __tmp_35, LvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut std_filesystem_filesystem_error___state,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std_filesystem_filesystem_error___state_::__new_block_39_struct_std_filesystem_filesystem_error___state ( p , FalseType , ) );
        std_shared_ptr_std_filesystem_filesystem_error___state_::__share_this_43_struct_std_filesystem_filesystem_error___state ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_filesystem_filesystem_error___state_ {
    pointer_: *mut std_filesystem_filesystem_error___state,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn __new_block_39_struct_std_filesystem_filesystem_error___state(
        mut p: *mut std_filesystem_filesystem_error___state,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std_filesystem_filesystem_error___state>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std_filesystem_filesystem_error___state_  = Box::leak(Box::new(<std___pointer_block_std_filesystem_filesystem_error___state_ >::zero_init()));
                    std___pointer_block_std_filesystem_filesystem_error___state_::constructor_1(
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
    unsafe fn __share_42_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std_filesystem_filesystem_error___state,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
    }
    unsafe fn __share_this_43_struct_std_filesystem_filesystem_error___state(
        this: LvalueRef<Self>,
        mut p: *mut std_filesystem_filesystem_error___state,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
        std_shared_ptr_std_filesystem_filesystem_error___state_::__share_42_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut std_filesystem___cpp2rust_directory,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std_filesystem___cpp2rust_directory_::__new_block_39_class_std_filesystem___cpp2rust_directory ( p , FalseType , ) );
        std_shared_ptr_std_filesystem___cpp2rust_directory_::__share_this_43_class_std_filesystem___cpp2rust_directory ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pointer_: *mut std_filesystem___cpp2rust_directory,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        let other = other.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        {
            temporary!(__tmp_36: std_shared_ptr_std_filesystem___cpp2rust_directory_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_36 = <std_shared_ptr_std_filesystem___cpp2rust_directory_>::default()
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std_filesystem___cpp2rust_directory {
        let this = this.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        return (*this).pointer_;
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_filesystem___cpp2rust_directory {
        let this = this.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        return !(((*this).pointer_).is_null());
    }
    unsafe fn __new_block_39_class_std_filesystem___cpp2rust_directory(
        mut p: *mut std_filesystem___cpp2rust_directory,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std_filesystem___cpp2rust_directory>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std_filesystem___cpp2rust_directory_ =
                        Box::leak(Box::new(
                            <std___pointer_block_std_filesystem___cpp2rust_directory_>::zero_init(),
                        ));
                    std___pointer_block_std_filesystem___cpp2rust_directory_::constructor_1(__p, p);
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
    unsafe fn __share_42_class_std_filesystem___cpp2rust_directory_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std_filesystem___cpp2rust_directory,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
    }
    unsafe fn __share_this_43_class_std_filesystem___cpp2rust_directory(
        this: LvalueRef<Self>,
        mut p: *mut std_filesystem___cpp2rust_directory,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        std_shared_ptr_std_filesystem___cpp2rust_directory_::__share_42_class_std_filesystem___cpp2rust_directory_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        let other = other.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        {
            temporary!(__tmp_37: std_shared_ptr_std_filesystem___cpp2rust_directory_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_37,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_9(
                            &raw mut __tmp_37,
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
impl MoveAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        let other = other.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        {
            temporary!(__tmp_38: std_shared_ptr_std_filesystem___cpp2rust_directory_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_38,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_11(
                            &raw mut __tmp_38,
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
impl Default for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std_filesystem___cpp2rust_directory_ {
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
pub struct std___pointer_block_std_filesystem_filesystem_error___state_ {
    pub __base: std___control_block,
    pointer_: *mut std_filesystem_filesystem_error___state,
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem_filesystem_error___state_>(
            c"St15__pointer_blockINSt10filesystem16filesystem_error7__stateEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem_filesystem_error___state_,
                __base
            )
                as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___pointer_block_std_filesystem_filesystem_error___state_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem_filesystem_error___state_,
                __base
            )
                as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem_filesystem_error___state_,
                __base
            )
                as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_filesystem_filesystem_error___state_::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std_filesystem_filesystem_error___state_,
                    __base
                )
                    as *mut std___pointer_block_std_filesystem_filesystem_error___state_,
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
        this: LvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std_filesystem_filesystem_error___state_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    unsafe fn delete_virtual(
        __p: *mut std___pointer_block_std_filesystem_filesystem_error___state_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        let __p =
            this.as_ptr() as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut p: *mut std_filesystem_filesystem_error___state,
    ) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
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
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem_filesystem_error___state_>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___pointer_block_std_filesystem_filesystem_error___state_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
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
pub struct std___pointer_block_std_filesystem___cpp2rust_directory_ {
    pub __base: std___control_block,
    pointer_: *mut std_filesystem___cpp2rust_directory,
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
            c"St15__pointer_blockINSt10filesystem20__cpp2rust_directoryEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem___cpp2rust_directory_,
                __base
            )
                as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                )
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem___cpp2rust_directory_,
                __base
            )
                as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem___cpp2rust_directory_,
                __base
            )
                as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_filesystem___cpp2rust_directory_::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std_filesystem___cpp2rust_directory_,
                    __base
                ) as *mut std___pointer_block_std_filesystem___cpp2rust_directory_,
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
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std_filesystem___cpp2rust_directory_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        let __p = this.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std_filesystem___cpp2rust_directory) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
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
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem___cpp2rust_directory_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_std_filesystem___cpp2rust_directory_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {}
pub unsafe fn make_shared_53(
    __return: *mut std_shared_ptr_std_filesystem_filesystem_error___state_,
    args_0: RvalueRef<std_filesystem_path>,
    args_1: RvalueRef<std_filesystem_path>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) {
    let args_0 = args_0.as_ptr() as *mut std_filesystem_path;
    let args_1 = args_1.as_ptr() as *mut std_filesystem_path;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    let mut p: *mut std_filesystem_filesystem_error___state = {
        let __p: *mut std_filesystem_filesystem_error___state = Box::leak(Box::new(
            <std_filesystem_filesystem_error___state>::zero_init(),
        ));
        std_filesystem_filesystem_error___state::constructor_1(
            __p,
            LvalueRef::bind(args_0),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_54(
    __return: *mut std_shared_ptr_std_filesystem_filesystem_error___state_,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: RvalueRef<std_filesystem_path>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) {
    let args_0 = args_0.as_ptr() as *const std_filesystem_path;
    let args_1 = args_1.as_ptr() as *mut std_filesystem_path;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    let mut p: *mut std_filesystem_filesystem_error___state = {
        let __p: *mut std_filesystem_filesystem_error___state = Box::leak(Box::new(
            <std_filesystem_filesystem_error___state>::zero_init(),
        ));
        std_filesystem_filesystem_error___state::constructor_1(
            __p,
            LvalueRef::bind(args_0),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_55(
    __return: *mut std_shared_ptr_std_filesystem_filesystem_error___state_,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: LvalueRef<Const<std_filesystem_path>>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) {
    let args_0 = args_0.as_ptr() as *const std_filesystem_path;
    let args_1 = args_1.as_ptr() as *const std_filesystem_path;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    let mut p: *mut std_filesystem_filesystem_error___state = {
        let __p: *mut std_filesystem_filesystem_error___state = Box::leak(Box::new(
            <std_filesystem_filesystem_error___state>::zero_init(),
        ));
        std_filesystem_filesystem_error___state::constructor_1(
            __p,
            LvalueRef::bind(args_0),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn operator_eq_56(
    a: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    b: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) -> bool {
    let a = a.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    let b = b.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    return (std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind(
        &raw const (*a),
    ))) == (std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind(
        &raw const (*b),
    )));
}
pub unsafe fn operator_ne_57(
    a: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    b: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) -> bool {
    let a = a.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    let b = b.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    return (std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind(
        &raw const (*a),
    ))) != (std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind(
        &raw const (*b),
    )));
}
pub static mut preferred_separator_58: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { '/' as libc::c_char });
pub type std_filesystem_path_format = u8;
pub const std_filesystem_path_format_native_format: std_filesystem_path_format = 0;
pub const std_filesystem_path_format_generic_format: std_filesystem_path_format = 1;
pub const std_filesystem_path_format_auto_format: std_filesystem_path_format = 2;
pub unsafe fn operator_div_59(
    __return: *mut std_filesystem_path,
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    __return.write((*a).clone());
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    std_filesystem_path::operator_div_assign(
        LvalueRef::bind(&raw mut (*result)),
        LvalueRef::bind(b),
    );
    _returned_result.release();
    return;
}
pub unsafe fn operator_eq_14(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        == (0);
}
pub unsafe fn operator_ne_60(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        != (0);
}
pub unsafe fn operator_lt_15(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        < (0);
}
pub unsafe fn operator_le_61(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        <= (0);
}
pub unsafe fn operator_gt_62(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        > (0);
}
pub unsafe fn operator_ge_63(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        >= (0);
}
pub unsafe fn operator_shl_64(
    os: LvalueRef<Stream>,
    p: LvalueRef<Const<std_filesystem_path>>,
) -> LvalueRef<Stream> {
    let os = os.as_ptr() as *mut Stream;
    let p = p.as_ptr() as *const std_filesystem_path;
    return LvalueRef::bind({
        temporary!(__tmp_39: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*os).put_str(&string_bytes(
                &(*temporary!(
                    __tmp_39,
                    std_filesystem_path::__cpp2rust_quoted(
                        LvalueRef::bind(&raw const (*p)),
                        &raw mut __tmp_39,
                    )
                )),
            ));
            &mut (*os)
        })
    });
}
pub unsafe fn operator_shr_65(
    is: LvalueRef<Stream>,
    p: LvalueRef<std_filesystem_path>,
) -> LvalueRef<Stream> {
    let is = is.as_ptr() as *mut Stream;
    let p = p.as_ptr() as *mut std_filesystem_path;
    let mut text: Vec<libc::c_char> = vec![0];
    let _dtor_text = DestroyGuard::new(&raw mut text);
    let mut c: libc::c_char = '\0' as libc::c_char;
    if (*{
        (*is).extract(&mut c);
        &mut (*is)
    })
    .is_failed()
    {
        return LvalueRef::bind(is);
    }
    if (c as i32) == (('\"' as libc::c_char) as i32) {
        'loop_: while (!(*{
            (*is).get_char(&mut c);
            &mut (*is)
        })
        .is_failed())
            && ((c as i32) != (('\"' as libc::c_char) as i32))
        {
            if ((c as i32) == (('\\' as libc::c_char) as i32))
                && ((*{
                    (*is).get_char(&mut c);
                    &mut (*is)
                })
                .is_failed())
            {
                break;
            }
            {
                (text).pop();
                (text).push(c);
                (text).push(0)
            };
        }
    } else {
        {
            (*is).unget();
        };
        {
            (*is).extract_string(&mut text);
        };
    }
    {
        temporary!(__tmp_40: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_40,
                std_filesystem_path::constructor_5(
                    &raw mut __tmp_40,
                    LvalueRef::bind(&text),
                    std_filesystem_path_format_auto_format
                )
            );
            assign!((*p) = RvalueRef(__tmp_40))
        }
    };
    return LvalueRef::bind(is);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct std_filesystem_path {
    pathname_: Vec<libc::c_char>,
}
impl std_filesystem_path {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).pathname_).write(vec![0]);
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_filesystem_path>) {
        let other = other.as_ptr() as *mut std_filesystem_path;
        (&raw mut (*this).pathname_).write(std::mem::replace(&mut (*other).pathname_, vec![0]));
        {
            ((*other).pathname_).clear();
            ((*other).pathname_).push(0)
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        s: RvalueRef<Vec<libc::c_char>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).pathname_).write(std::mem::replace(&mut (*s), vec![0]));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).pathname_).write((*s).clone());
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut s: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_41: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_41 = CxxAllocator::zero_init());
                basic_string_construct_66(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&s),
                    LvalueRef::bind(&mut __tmp_41),
                )
            }
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        mut s: *const libc::c_char,
        mut _a1: std_filesystem_path_format,
    ) {
        (&raw mut (*this).pathname_).write(
            std::slice::from_raw_parts(s, (0..).take_while(|&i| *(s).add(i) != 0).count() + 1)
                .to_vec(),
        );
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        mut s: *const i32,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_43: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_42: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_42, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_42, s , LvalueRef::bind(temporary!(__tmp_43 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_42),
                )
            }
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_filesystem_path::__cpp2rust_encode(&raw mut (*this).pathname_, LvalueRef::bind(s));
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut s: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_45: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_44: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_44, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_14_3(&raw mut __tmp_44, LvalueRef::bind(& s ), LvalueRef::bind(temporary!(__tmp_45 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_44),
                )
            }
        };
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        mut s: *const u16,
        mut _a1: std_filesystem_path_format,
    ) {
        std_filesystem_path::constructor_13(
            this,
            {
                let mut __v: std_basic_string_view_char16_t__std_char_traits_char16_t__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_4(
                    &raw mut __v,
                    s,
                );
                __v
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s =  s.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        std_filesystem_path::constructor_13(this, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind(&raw const ( * s ) ) , ) , std_filesystem_path_format_auto_format ) ;
    }
    pub unsafe fn constructor_13(
        this: *mut Self,
        mut s: std_basic_string_view_char16_t__std_char_traits_char16_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        (&raw mut (*this).pathname_).write(vec![0]);
        object!(wide, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        {
            let mut i: usize = 0_usize;
            'loop_: while (i)
                < (std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                    LvalueRef::bind(&raw const s),
                ))
            {
                'for_body: {
                    let mut c : u32 =   ( * ((std_basic_string_view_char16_t__std_char_traits_char16_t__ :: operator_index ( LvalueRef::bind(&raw const s ) , i , ) ).as_ptr() as *const u16 ) ) as u32   ;
                    if ((c) >= (55296_u32))
                        && ((c) < (56320_u32))
                        && (((i).wrapping_add(1_usize))
                            < (std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                                LvalueRef::bind(&raw const s),
                            )))
                    {
                        c = ( ( 65536_u32 ) . wrapping_add (     (   ( c ) . wrapping_sub ( 55296_u32 )   ) << ( 10 )     ) ) . wrapping_add (   (   (   ( * ((std_basic_string_view_char16_t__std_char_traits_char16_t__ :: operator_index ( LvalueRef::bind(&raw const s ) ,   * i .prefix_inc()   , ) ).as_ptr() as *const u16 ) ) as i32   ) - ( 56320 )   ) as u32   ) ;
                    }
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut wide ) ,   c as i32   , ) ;
                }
                i.prefix_inc();
            }
        }
        {
            temporary!(__tmp_46: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (*this).pathname_ = std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_46,
                        std_filesystem_path::__cpp2rust_encode(
                            &raw mut __tmp_46,
                            LvalueRef::bind(&wide),
                        )
                    ))),
                    vec![0],
                );
            }
        };
    }
    pub unsafe fn constructor_14(
        this: *mut Self,
        mut s: *const u32,
        mut _a1: std_filesystem_path_format,
    ) {
        std_filesystem_path::constructor_16(
            this,
            {
                let mut __v: std_basic_string_view_char32_t__std_char_traits_char32_t__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_4(
                    &raw mut __v,
                    s,
                );
                __v
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub unsafe fn constructor_15(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s =  s.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        std_filesystem_path::constructor_16(this, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind(&raw const ( * s ) ) , ) , std_filesystem_path_format_auto_format ) ;
    }
    pub unsafe fn constructor_16(
        this: *mut Self,
        mut s: std_basic_string_view_char32_t__std_char_traits_char32_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_48: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_47: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_47, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(&raw mut __tmp_47, std_basic_string_view_char32_t__std_char_traits_char32_t__::begin ( LvalueRef::bind(&raw const s ) , ) , std_basic_string_view_char32_t__std_char_traits_char32_t__::end ( LvalueRef::bind(&raw const s ) , ) , LvalueRef::bind(temporary!(__tmp_48 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_47),
                )
            }
        };
    }
    pub unsafe fn operator_assign_20(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        {
            (*this).pathname_ = std::mem::replace(&mut (*s), vec![0]);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_21(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        {
            (*this).pathname_ = (*s).clone();
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_22(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let mut __s = ::std::slice::from_raw_parts(s, libc::strlen(s)).to_vec();
            __s.push(0);
            ((*this).pathname_) = __s;
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_23(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_20(
                LvalueRef::bind(&raw mut (*this)),
                RvalueRef::bind(s),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn assign_24(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_21(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(s),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn assign_25(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_22(LvalueRef::bind(&raw mut (*this)), s))
                .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn operator_div_assign(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        if (std_filesystem_path::is_absolute(LvalueRef::bind(&raw const (*p))))
            || (std_filesystem_path::empty(LvalueRef::bind((this).cast_const())))
        {
            return LvalueRef::bind(
                &mut (*((assign!((*this) = *p)).as_ptr() as *mut std_filesystem_path)),
            );
        }
        if std_filesystem_path::has_filename(LvalueRef::bind((this).cast_const())) {
            {
                ((*this).pathname_).pop();
                ((*this).pathname_).push('/' as libc::c_char);
                ((*this).pathname_).push(0)
            };
        }
        {
            ((*this).pathname_).append_chars(((*p).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_div_assign(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(p),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn operator_add_assign_30(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        {
            ((*this).pathname_).append_chars(((*p).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_31(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        {
            ((*this).pathname_).append_chars((*s).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_32(
        this: LvalueRef<Self>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        basic_string_operator_PlusEqual_67(
            LvalueRef::bind(&mut (*this).pathname_),
            LvalueRef::bind(&s),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_33(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let __s = ::std::slice::from_raw_parts(s, libc::strlen(s)).to_vec();
            ((*this).pathname_).append_chars(&__s);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_34(
        this: LvalueRef<Self>,
        mut c: libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let mut __tmp_49 = { c };
            ((*this).pathname_).pop();
            ((*this).pathname_).push(__tmp_49);
            ((*this).pathname_).push(0)
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn concat(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_add_assign_30(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(p),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            ((*this).pathname_).clear();
            ((*this).pathname_).push(0)
        };
    }
    pub unsafe fn make_preferred(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn remove_filename(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let mut __tmp_50 =
                { std_filesystem_path::filename_position(LvalueRef::bind((this).cast_const())) };
            ((*this).pathname_).replace_chars(__tmp_50, usize::MAX, &[]);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_filename(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let replacement = replacement.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::remove_filename(LvalueRef::bind(this));
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_div_assign(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(replacement),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn replace_extension(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let replacement = replacement.as_ptr() as *const std_filesystem_path;
        let position: usize =
            std_filesystem_path::extension_position(LvalueRef::bind((this).cast_const()));
        if (position) != (usize::MAX) {
            {
                ((*this).pathname_).replace_chars(position, usize::MAX, &[]);
            };
        }
        if (!(std_filesystem_path::empty(LvalueRef::bind(&raw const (*replacement)))))
            && (((&(*replacement)).pathname_[0_usize] as i32) != (('.' as libc::c_char) as i32))
        {
            {
                ((*this).pathname_).pop();
                ((*this).pathname_).push('.' as libc::c_char);
                ((*this).pathname_).push(0)
            };
        }
        {
            ((*this).pathname_).append_chars(((*replacement).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_filesystem_path>) {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let other = other.as_ptr() as *mut std_filesystem_path;
        {
            let _self_: *mut Vec<libc::c_char> = &mut (*this).pathname_;
            let _other: *mut Vec<libc::c_char> = &mut (*other).pathname_;
            basic_string_swap_68(LvalueRef::bind(_self_), LvalueRef::bind(_other))
        };
    }
    pub unsafe fn native(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = this.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(&(*this).pathname_);
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_filesystem_path;
        return ((*this).pathname_).as_ptr();
    }
    pub unsafe fn to_Veclibcc_char(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn generic_string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write({
            temporary!(__tmp_51: std_filesystem_path = ZeroInitialization::zero_init());
            std::mem::replace(
                &mut (*(temporary!(
                    __tmp_51,
                    std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_51,)
                )))
                .pathname_,
                vec![0],
            )
        });
        return;
    }
    pub unsafe fn wstring(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::__cpp2rust_decode(__return, LvalueRef::bind(&(*this).pathname_));
        return;
    }
    pub unsafe fn generic_wstring(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_52: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::wstring(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_52,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_52,)
                    ))),
                ),
                __return,
            )
        };
        return;
    }
    pub unsafe fn u16string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let result: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = __return as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1(__return) ;
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        {
            temporary!(__tmp_53: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            let __range2 : *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = temporary!(__tmp_53, std_filesystem_path::wstring ( LvalueRef::bind(this ) , &raw mut __tmp_53 , ) ) ;
            let mut __begin2 : *mut i32 = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(&raw mut ( * __range2 ) ) , ) ;
            let mut __end2: *mut i32 =
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind(&raw mut (*__range2)),
                );
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let mut c: i32 = *__begin2;
                let mut code: u32 = c as u32;
                if (code) >= (65536_u32) {
                    code = (code).wrapping_sub(65536_u32);
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind(&raw mut ( * result ) ) ,   ( ( 55296_u32 ) . wrapping_add (     ( code ) >> ( 10 )     ) ) as u16   , ) ;
                    code = (56320_u32).wrapping_add((code) & (1023_u32));
                }
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind(&raw mut ( * result ) ) ,   code as u16   , ) ;
            }
        }
        _returned_result.release();
        return;
    }
    pub unsafe fn generic_u16string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_54: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::u16string(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_54,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_54,)
                    ))),
                ),
                __return,
            )
        };
        return;
    }
    pub unsafe fn u32string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        object!(
            wide,
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            |wide| std_filesystem_path::wstring(LvalueRef::bind(this), wide,)
        );
        {
            temporary!(__tmp_55: CxxAllocator<u32> = ZeroInitialization::zero_init());
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_12_1(__return, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const wide ) , ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const wide ) , ) , LvalueRef::bind(temporary!(__tmp_55 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn generic_u32string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_56: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::u32string(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_56,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_56,)
                    ))),
                ),
                __return,
            )
        };
        return;
    }
    pub unsafe fn u8string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn generic_u8string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write({
            temporary!(__tmp_57: std_filesystem_path = ZeroInitialization::zero_init());
            std::mem::replace(
                &mut (*(temporary!(
                    __tmp_57,
                    std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_57,)
                )))
                .pathname_,
                vec![0],
            )
        });
        return;
    }
    pub unsafe fn compare_59(
        this: LvalueRef<Const<Self>>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        return {
            temporary!(__tmp_58: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_58,
                    std_filesystem_path::constructor_5(
                        &raw mut __tmp_58,
                        LvalueRef::bind(s),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_58),
                )
            }
        };
    }
    pub unsafe fn compare_60(
        this: LvalueRef<Const<Self>>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_59: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_59,
                    std_filesystem_path::constructor_6(
                        &raw mut __tmp_59,
                        s,
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_59),
                )
            }
        };
    }
    pub unsafe fn compare_61(this: LvalueRef<Const<Self>>, mut s: *const libc::c_char) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_60: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_60,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_60,
                        s,
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_60),
                )
            }
        };
    }
    pub unsafe fn root_name(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::constructor_1(__return);
        return;
    }
    pub unsafe fn root_directory(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        if std_filesystem_path::has_root_directory(LvalueRef::bind(this)) {
            std_filesystem_path::constructor_7(
                __return,
                c"/".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_1(__return);
        };
        return;
    }
    pub unsafe fn root_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::root_directory(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn relative_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_61: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_61 = {
                        let mut __tmp_62 =
                            { std_filesystem_path::relative_position(LvalueRef::bind(this)) };
                        let __range = (__tmp_62)
                            ..::std::cmp::min(
                                (__tmp_62).saturating_add(usize::MAX),
                                ((*this).pathname_).len() - 1,
                            );
                        let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn parent_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        if !(std_filesystem_path::has_relative_path(LvalueRef::bind(this))) {
            __return.write((*this).clone());
            return;
        }
        let mut end: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        'loop_: while ((end) > (0_usize))
            && (((&(*this)).pathname_[(end).wrapping_sub(1_usize)] as i32)
                == (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        {
            temporary!(__tmp_63: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if ((end) == (0_usize))
                && (std_filesystem_path::has_root_directory(LvalueRef::bind(this)))
            {
                std_filesystem_path::constructor_7(
                    __return,
                    c"/".as_ptr(),
                    std_filesystem_path_format_auto_format,
                );
            } else {
                std_filesystem_path::constructor_4(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_63 = {
                            let __range = (0_usize)
                                ..::std::cmp::min(
                                    (0_usize).saturating_add(end),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub unsafe fn filename(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_64: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_64 = {
                        let mut __tmp_65 =
                            { std_filesystem_path::filename_position(LvalueRef::bind(this)) };
                        let __range = (__tmp_65)
                            ..::std::cmp::min(
                                (__tmp_65).saturating_add(usize::MAX),
                                ((*this).pathname_).len() - 1,
                            );
                        let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn stem(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let start: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        let end: usize = std_filesystem_path::extension_position(LvalueRef::bind(this));
        {
            temporary!(__tmp_66: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_66 = if (end) == (usize::MAX) {
                        {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    } else {
                        {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add((end).wrapping_sub(start)),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn extension(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let start: usize = std_filesystem_path::extension_position(LvalueRef::bind(this));
        {
            temporary!(__tmp_67: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if (start) == (usize::MAX) {
                std_filesystem_path::constructor_1(__return);
            } else {
                std_filesystem_path::constructor_4(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_67 = {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return ((*this).pathname_).len() <= 1;
    }
    pub unsafe fn has_root_name(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return false;
    }
    pub unsafe fn has_root_directory(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (!(((*this).pathname_).len() <= 1))
            && (((&(*this)).pathname_[0_usize] as i32) == (('/' as libc::c_char) as i32));
    }
    pub unsafe fn has_root_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return std_filesystem_path::has_root_directory(LvalueRef::bind(this));
    }
    pub unsafe fn has_relative_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (std_filesystem_path::relative_position(LvalueRef::bind(this)))
            != (((*this).pathname_).len() - 1);
    }
    pub unsafe fn has_parent_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_68: std_filesystem_path = ZeroInitialization::zero_init());
            !(std_filesystem_path::empty(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_68,
                    std_filesystem_path::parent_path(LvalueRef::bind(this), &raw mut __tmp_68,)
                ))),
            )))
        };
    }
    pub unsafe fn has_filename(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (std_filesystem_path::filename_position(LvalueRef::bind(this)))
            != (((*this).pathname_).len() - 1);
    }
    pub unsafe fn has_stem(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return std_filesystem_path::has_filename(LvalueRef::bind(this));
    }
    pub unsafe fn has_extension(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (std_filesystem_path::extension_position(LvalueRef::bind(this))) != (usize::MAX);
    }
    pub unsafe fn is_absolute(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return std_filesystem_path::has_root_directory(LvalueRef::bind(this));
    }
    pub unsafe fn is_relative(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return !(std_filesystem_path::has_root_directory(LvalueRef::bind(this)));
    }
    pub unsafe fn lexically_proximate(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let base = base.as_ptr() as *const std_filesystem_path;
        object!(result, std_filesystem_path, |result| {
            std_filesystem_path::lexically_relative(
                LvalueRef::bind(this),
                result,
                LvalueRef::bind(base),
            )
        });
        __return.write(
            (*if std_filesystem_path::empty(LvalueRef::bind(&raw const result)) {
                &(*this) as *const std_filesystem_path
            } else {
                &result as *const std_filesystem_path
            })
            .clone(),
        );
        return;
    }
    pub unsafe fn __cpp2rust_quoted(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let mut result: Vec<libc::c_char> = vec!['\"' as libc::c_char; (1_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).pathname_).len() - 1) {
                'for_body: {
                    if (((&(*this)).pathname_[i] as i32) == (('\"' as libc::c_char) as i32))
                        || (((&(*this)).pathname_[i] as i32) == (('\\' as libc::c_char) as i32))
                    {
                        {
                            (result).pop();
                            (result).push('\\' as libc::c_char);
                            (result).push(0)
                        };
                    }
                    {
                        let mut __tmp_69 = { (&(*this)).pathname_[i] };
                        (result).pop();
                        (result).push(__tmp_69);
                        (result).push(0)
                    };
                }
                i.prefix_inc();
            }
        }
        {
            (result).pop();
            (result).push('\"' as libc::c_char);
            (result).push(0)
        };
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    unsafe fn filename_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_filesystem_path;
        let separator: usize = ((*this).pathname_).rfind_chars(&['/' as libc::c_char], usize::MAX);
        return if (separator) == (usize::MAX) {
            0_usize
        } else {
            (separator).wrapping_add(1_usize)
        };
    }
    unsafe fn extension_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_filesystem_path;
        let start: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        let dot: usize = ((*this).pathname_).rfind_chars(&['.' as libc::c_char], usize::MAX);
        if ((dot) == (usize::MAX))
            || ((dot) <= (start))
            || (((dot) == ((start).wrapping_add(1_usize)))
                && (((&(*this)).pathname_[start] as i32) == (('.' as libc::c_char) as i32))
                && (((dot).wrapping_add(1_usize)) == (((*this).pathname_).len() - 1)))
        {
            return usize::MAX;
        }
        return dot;
    }
    unsafe fn relative_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_filesystem_path;
        let mut position: usize = 0_usize;
        'loop_: while ((position) < (((*this).pathname_).len() - 1))
            && (((&(*this)).pathname_[position] as i32) == (('/' as libc::c_char) as i32))
        {
            position.prefix_inc();
        }
        return position;
    }
    unsafe fn __cpp2rust_encode(
        __return: *mut Vec<libc::c_char>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let s = s.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while   ( i ) < ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const ( * s ) ) , ) )   { 'for_body: { let c : u32 =   ( * ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_49 ( LvalueRef::bind(&raw const ( * s ) ) , i , ) ).as_ptr() as *const i32 ) ) as u32   ;
;
;
if   ( c ) < ( 128_u32 )   { {(result ).pop(); (result ).push(   c as libc::c_char    ); (result ).push(0)} ;
break 'for_body ;
} if   ( c ) < ( 2048_u32 )   { {(result ).pop(); (result ).push(   (   ( 192_u32 ) | (     ( c ) >> ( 6 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} else { if   ( c ) < ( 65536_u32 )   { {(result ).pop(); (result ).push(   (   ( 224_u32 ) | (     ( c ) >> ( 12 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} else { {(result ).pop(); (result ).push(   (   ( 240_u32 ) | (     ( c ) >> ( 18 )     )   ) as libc::c_char    ); (result ).push(0)} ;
{(result ).pop(); (result ).push(   (   ( 128_u32 ) | (     (     ( c ) >> ( 12 )     ) & ( 63_u32 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} {(result ).pop(); (result ).push(   (   ( 128_u32 ) | (     (     ( c ) >> ( 6 )     ) & ( 63_u32 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} {(result ).pop(); (result ).push(   (   ( 128_u32 ) | (     ( c ) & ( 63_u32 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} i .prefix_inc() ;
}
        }
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    unsafe fn generic(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut __begin2: RandomAccessIterator<libc::c_char> =
                RandomAccessIterator::Vec(((*this).pathname_).as_ptr().cast_mut());
            let mut __end2: RandomAccessIterator<libc::c_char> = RandomAccessIterator::Vec(
                ((*this).pathname_)
                    .as_ptr()
                    .add(((*this).pathname_).len() - 1)
                    .cast_mut(),
            );
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let mut c: libc::c_char =
                    *((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                        as *const libc::c_char);
                if ((c as i32) != (('/' as libc::c_char) as i32))
                    || ((result).len() <= 1)
                    || (((*{
                        let __n = (result).len() - 2;
                        &mut (result)[__n]
                    }) as i32)
                        != (('/' as libc::c_char) as i32))
                {
                    {
                        (result).pop();
                        (result).push(c);
                        (result).push(0)
                    };
                }
            }
        }
        std_filesystem_path::constructor_5(
            __return,
            LvalueRef::bind(&result),
            std_filesystem_path_format_auto_format,
        );
        return;
    }
}
impl MoveAssignable for std_filesystem_path {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_filesystem_path>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let other = other.as_ptr() as *mut std_filesystem_path;
        if (this) != (other) {
            {
                (*this).pathname_ = std::mem::replace(&mut (*other).pathname_, vec![0]);
            };
            {
                ((*other).pathname_).clear();
                ((*other).pathname_).push(0)
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_69(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path_iterator;
    let b = b.as_ptr() as *const std_filesystem_path_iterator;
    return (((*a).path_) == ((*b).path_)) && (((*a).position_) == ((*b).position_));
}
pub unsafe fn operator_ne_70(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path_iterator;
    let b = b.as_ptr() as *const std_filesystem_path_iterator;
    return !({
        let _a: *const std_filesystem_path_iterator = a;
        operator_eq_69(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_path_iterator {
    path_: *const std_filesystem_path,
    position_: usize,
    element_: std_filesystem_path,
}
impl std_filesystem_path_iterator {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).path_).write(std::ptr::null());
        (&raw mut (*this).position_).write(0_usize);
        std_filesystem_path::constructor_1(&raw mut (*this).element_);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut p: *const std_filesystem_path,
        mut position: usize,
    ) {
        (&raw mut (*this).path_).write(p);
        (&raw mut (*this).position_).write(position);
        std_filesystem_path::constructor_1(&raw mut (*this).element_);
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_path_iterator;
        return LvalueRef::bind(&(*this).element_);
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const std_filesystem_path {
        let this = this.as_ptr() as *const std_filesystem_path_iterator;
        return &(*this).element_ as *const std_filesystem_path;
    }
    pub unsafe fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s: *const Vec<libc::c_char> =
            (std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>;
        let size: usize = (*s).len() - 1;
        if (((*this).position_) < (size))
            && (((&(*s))[(*this).position_] as i32) != (('/' as libc::c_char) as i32))
        {
            (*this).position_ = (*s).find_chars(&['/' as libc::c_char], (*this).position_);
            if ((*this).position_) == (usize::MAX) {
                (*this).position_ = (size).wrapping_add(1_usize);
            } else {
                std_filesystem_path_iterator::skip_separators(
                    LvalueRef::bind(this),
                    LvalueRef::bind(s),
                );
            }
        } else if ((*this).position_) < (size) {
            std_filesystem_path_iterator::skip_separators(
                LvalueRef::bind(this),
                LvalueRef::bind(s),
            );
            if ((*this).position_) == (size) {
                (*this).position_ = (size).wrapping_add(1_usize);
            }
        } else {
            (*this).position_ = (size).wrapping_add(1_usize);
        }
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        __return: *mut std_filesystem_path_iterator,
        mut _a0: i32,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let old: *mut std_filesystem_path_iterator = __return as *mut std_filesystem_path_iterator;
        __return.write((*this).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut (*this)));
        _returned_old.release();
        return;
    }
    pub unsafe fn operator_dec_7(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s: *const Vec<libc::c_char> =
            (std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>;
        let mut end: usize = (*this).position_;
        if (end) > ((*s).len() - 1) {
            end = (*s).len() - 1;
            if (((&(*s))[(end).wrapping_sub(1_usize)] as i32) == (('/' as libc::c_char) as i32))
                && (std_filesystem_path::has_relative_path(LvalueRef::bind(
                    &raw const (*(*this).path_),
                )))
            {
                (*this).position_ = end;
                std_filesystem_path_iterator::load(LvalueRef::bind(this));
                return LvalueRef::bind(&mut (*this));
            }
        }
        'loop_: while ((end) > (0_usize))
            && (((&(*s))[(end).wrapping_sub(1_usize)] as i32) == (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        'loop_: while ((end) > (0_usize))
            && (((&(*s))[(end).wrapping_sub(1_usize)] as i32) != (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        (*this).position_ = end;
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_dec_8(
        this: LvalueRef<Self>,
        __return: *mut std_filesystem_path_iterator,
        mut _a0: i32,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let old: *mut std_filesystem_path_iterator = __return as *mut std_filesystem_path_iterator;
        __return.write((*this).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind(&raw mut (*this)));
        _returned_old.release();
        return;
    }
    unsafe fn skip_separators(this: LvalueRef<Self>, s: LvalueRef<Const<Vec<libc::c_char>>>) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        'loop_: while (((*this).position_) < ((*s).len() - 1))
            && (((&(*s))[(*this).position_] as i32) == (('/' as libc::c_char) as i32))
        {
            (*this).position_.prefix_inc();
        }
    }
    unsafe fn load(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s: *const Vec<libc::c_char> =
            (std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>;
        if ((*this).position_) >= ((*s).len() - 1) {
            std_filesystem_path::clear(LvalueRef::bind(&raw mut (*this).element_));
        } else if ((&(*s))[(*this).position_] as i32) == (('/' as libc::c_char) as i32) {
            std_filesystem_path::operator_assign_22(
                LvalueRef::bind(&raw mut (*this).element_),
                c"/".as_ptr(),
            );
        } else {
            let mut end: usize = (*s).find_chars(&['/' as libc::c_char], (*this).position_);
            if (end) == (usize::MAX) {
                end = (*s).len() - 1;
            }
            {
                temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_70 = {
                            let mut __tmp_71 = { (*this).position_ };
                            let __range = (__tmp_71)
                                ..::std::cmp::min(
                                    (__tmp_71)
                                        .saturating_add((end).wrapping_sub((*this).position_)),
                                    (*s).len() - 1,
                                );
                            let mut __tmp1 = (&(*s))[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    );
                    std_filesystem_path::operator_assign_20(
                        LvalueRef::bind(&raw mut (*this).element_),
                        RvalueRef::bind(&mut __tmp_70),
                    )
                }
            };
        }
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_filesystem_path_iterator>) {
        let _a0 = _a0.as_ptr() as *mut std_filesystem_path_iterator;
        (&raw mut (*this).path_).write((*_a0).path_);
        (&raw mut (*this).position_).write((*_a0).position_);
        std_filesystem_path::constructor_3(
            &raw mut (*this).element_,
            RvalueRef::bind(&mut (*_a0).element_),
        );
    }
}
impl IteratorTraits for std_filesystem_path_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = *const std_filesystem_path;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std_filesystem_path {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path_iterator) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path_iterator::constructor_2(
            __return,
            this,
            if std_filesystem_path::empty(LvalueRef::bind(this)) {
                1
            } else {
                0
            } as usize,
        );
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn end(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path_iterator) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path_iterator::constructor_2(
            __return,
            this,
            (((*this).pathname_).len() - 1).wrapping_add(1_usize),
        );
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn compare_58(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        if (std_filesystem_path::has_root_directory(LvalueRef::bind(this)) as i32)
            != (std_filesystem_path::has_root_directory(LvalueRef::bind(&raw const (*p))) as i32)
        {
            return if std_filesystem_path::has_root_directory(LvalueRef::bind(this)) {
                1
            } else {
                -1_i32
            };
        }
        object!(a, std_filesystem_path_iterator, |a| {
            std_filesystem_path::begin(LvalueRef::bind(this), a)
        });
        object!(b, std_filesystem_path_iterator, |b| {
            std_filesystem_path::begin(LvalueRef::bind(&raw const (*p)), b)
        });
        object!(a_end, std_filesystem_path_iterator, |a_end| {
            std_filesystem_path::end(LvalueRef::bind(this), a_end)
        });
        object!(b_end, std_filesystem_path_iterator, |b_end| {
            std_filesystem_path::end(LvalueRef::bind(&raw const (*p)), b_end)
        });
        'loop_: while ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) {
            let order: i32 = (*((std_filesystem_path::native(LvalueRef::bind(
                &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                    &raw const a,
                ))),
            )))
            .as_ptr() as *const Vec<libc::c_char>))
                .compare_chars(
                    (*((std_filesystem_path::native(LvalueRef::bind(
                        &raw const (*std_filesystem_path_iterator::operator_arrow(
                            LvalueRef::bind(&raw const b),
                        )),
                    )))
                    .as_ptr() as *const Vec<libc::c_char>))
                        .chars(),
                ) as i32;
            if (order) != (0) {
                return order;
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        return if {
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        } {
            1
        } else {
            if {
                let _a: *const std_filesystem_path_iterator = &b;
                operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
            } {
                -1_i32
            } else {
                0
            }
        };
    }
}
impl std_filesystem_path {
    pub unsafe fn lexically_normal(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        if std_filesystem_path::empty(LvalueRef::bind(this)) {
            std_filesystem_path::constructor_1(__return);
            return;
        }
        let absolute: bool = std_filesystem_path::has_root_directory(LvalueRef::bind(this));
        object!(names, CxxVector<Vec<libc::c_char>>, |names| {
            Constructor::construct(names, ())
        });
        let mut is_directory: bool = false;
        {
            object!(it, std_filesystem_path_iterator, |it| {
                std_filesystem_path::begin(LvalueRef::bind(this), it)
            });
            'loop_: while {
                temporary!(__tmp_72: std_filesystem_path_iterator = ZeroInitialization::zero_init());
                {
                    let _a: *const std_filesystem_path_iterator = &it;
                    temporary!(
                        __tmp_72,
                        std_filesystem_path::end(LvalueRef::bind(this), &raw mut __tmp_72,)
                    );
                    operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_72))
                }
            } {
                'for_body: {
                    let name: *const Vec<libc::c_char> =
                        (std_filesystem_path::native(LvalueRef::bind(
                            &raw const (*std_filesystem_path_iterator::operator_arrow(
                                LvalueRef::bind(&raw const it),
                            )),
                        )))
                        .as_ptr() as *const Vec<libc::c_char>;
                    if (*name) == {
                        std::slice::from_raw_parts(
                            c"/".as_ptr(),
                            (0..).take_while(|&i| *(c"/".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    } {
                        break 'for_body;
                    }
                    if ((*name).len() <= 1)
                        || ((*name) == {
                            std::slice::from_raw_parts(
                                c".".as_ptr(),
                                (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        })
                    {
                        is_directory = true;
                    } else if (*name) != {
                        std::slice::from_raw_parts(
                            c"..".as_ptr(),
                            (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    } {
                        CxxVector::push_back(
                            (&mut names).bind_lvalue(),
                            (name).bind_lvalue_const(),
                        );
                        is_directory = false;
                    } else if (!((names).empty()))
                        && ((*(names).back()) != {
                            std::slice::from_raw_parts(
                                c"..".as_ptr(),
                                (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        })
                    {
                        CxxVector::pop_back((&mut names).bind_lvalue());
                        is_directory = true;
                    } else if !(absolute) {
                        CxxVector::push_back(
                            (&mut names).bind_lvalue(),
                            (name).bind_lvalue_const(),
                        );
                        is_directory = false;
                    }
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut it));
            }
        }
        let mut result: Vec<libc::c_char> = {
            let mut __tmp_73 = {
                if absolute {
                    c"/".as_ptr()
                } else {
                    c"".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_73,
                (0..).take_while(|&i| *(__tmp_73).add(i) != 0).count() + 1,
            )
            .to_vec()
        };
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((names).size()) {
                'for_body: {
                    if (i) > (0_usize) {
                        {
                            (result).pop();
                            (result).push('/' as libc::c_char);
                            (result).push(0)
                        };
                    }
                    {
                        (result).append_chars((*(names).element(i)).chars());
                    };
                }
                i.prefix_inc();
            }
        }
        if (is_directory)
            && (!((names).empty()))
            && ((*(names).back()) != {
                std::slice::from_raw_parts(
                    c"..".as_ptr(),
                    (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
        {
            {
                (result).pop();
                (result).push('/' as libc::c_char);
                (result).push(0)
            };
        }
        if (result).len() <= 1 {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_5(
                __return,
                LvalueRef::bind(&result),
                std_filesystem_path_format_auto_format,
            );
        };
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn lexically_relative(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let base = base.as_ptr() as *const std_filesystem_path;
        if (std_filesystem_path::is_absolute(LvalueRef::bind(this)) as i32)
            != (std_filesystem_path::is_absolute(LvalueRef::bind(&raw const (*base))) as i32)
        {
            std_filesystem_path::constructor_1(__return);
            return;
        }
        object!(a, std_filesystem_path_iterator, |a| {
            std_filesystem_path::begin(LvalueRef::bind(this), a)
        });
        object!(b, std_filesystem_path_iterator, |b| {
            std_filesystem_path::begin(LvalueRef::bind(&raw const (*base)), b)
        });
        object!(a_end, std_filesystem_path_iterator, |a_end| {
            std_filesystem_path::end(LvalueRef::bind(this), a_end)
        });
        object!(b_end, std_filesystem_path_iterator, |b_end| {
            std_filesystem_path::end(LvalueRef::bind(&raw const (*base)), b_end)
        });
        'loop_: while ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) && ({
            let _a: *const std_filesystem_path =
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const a)))
                    .as_ptr() as *const std_filesystem_path));
            let _b: *const std_filesystem_path =
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const b)))
                    .as_ptr() as *const std_filesystem_path));
            operator_eq_14(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        if ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_eq_69(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_eq_69(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let mut depth: i32 = 0;
        'loop_: while {
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        } {
            'for_body: {
                if (*((std_filesystem_path::native(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))
                .as_ptr() as *const Vec<libc::c_char>))
                    == {
                        std::slice::from_raw_parts(
                            c"..".as_ptr(),
                            (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                {
                    depth.prefix_dec();
                } else if (!(std_filesystem_path::empty(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))) && ((*((std_filesystem_path::native(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))
                .as_ptr() as *const Vec<libc::c_char>))
                    != {
                        std::slice::from_raw_parts(
                            c".".as_ptr(),
                            (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    })
                {
                    depth.prefix_inc();
                }
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        if ((depth) == (0))
            && (({
                let _a: *const std_filesystem_path_iterator = &a;
                operator_eq_69(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
            }) || (std_filesystem_path::empty(LvalueRef::bind(
                &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                    &raw const a,
                ))),
            ))))
        {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
        std_filesystem_path::constructor_1(__return);
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        if (depth) >= (0) {
            'loop_: while (depth) > (0) {
                'for_body: {
                    {
                        temporary!(__tmp_74: std_filesystem_path = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_74,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_74,
                                    c"..".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std_filesystem_path::operator_div_assign(
                                LvalueRef::bind(&raw mut (*result)),
                                LvalueRef::bind(&mut __tmp_74),
                            )
                        }
                    };
                }
                depth.prefix_dec();
            }
            'loop_: while {
                let _a: *const std_filesystem_path_iterator = &a;
                operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
            } {
                'for_body: {
                    std_filesystem_path::operator_div_assign(
                        LvalueRef::bind(&raw mut (*result)),
                        LvalueRef::bind(
                            &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                &raw const a,
                            )))
                            .as_ptr()
                                as *const std_filesystem_path)),
                        ),
                    );
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            }
        }
        _returned_result.release();
        return;
    }
}
pub unsafe fn swap_71(a: LvalueRef<std_filesystem_path>, b: LvalueRef<std_filesystem_path>) {
    let a = a.as_ptr() as *mut std_filesystem_path;
    let b = b.as_ptr() as *mut std_filesystem_path;
    std_filesystem_path::swap(LvalueRef::bind(&raw mut (*a)), LvalueRef::bind(b));
}
pub unsafe fn hash_value_13(p: LvalueRef<Const<std_filesystem_path>>) -> usize {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut seed: usize = 0_usize;
    {
        object!(it, std_filesystem_path_iterator, |it| {
            std_filesystem_path::begin(LvalueRef::bind(&raw const (*p)), it)
        });
        'loop_: while {
            temporary!(__tmp_75: std_filesystem_path_iterator = ZeroInitialization::zero_init());
            {
                let _a: *const std_filesystem_path_iterator = &it;
                temporary!(
                    __tmp_75,
                    std_filesystem_path::end(LvalueRef::bind(&raw const (*p)), &raw mut __tmp_75,)
                );
                operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_75))
            }
        } {
            'for_body: {
                seed ^= (((StringHash::hash(
                    &(*((std_filesystem_path::native(LvalueRef::bind(
                        &raw const (*std_filesystem_path_iterator::operator_arrow(
                            LvalueRef::bind(&raw const it),
                        )),
                    )))
                    .as_ptr() as *const Vec<libc::c_char>)),
                ))
                .wrapping_add(2654435769_usize))
                .wrapping_add((seed) << (6)))
                .wrapping_add((seed) >> (2));
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut it));
        }
    }
    return seed;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_filesystem_error___state {
    pub path1: std_filesystem_path,
    pub path2: std_filesystem_path,
    pub what: Vec<libc::c_char>,
}
impl std_filesystem_filesystem_error___state {
    pub unsafe fn constructor_1(
        this: *mut Self,
        p1: LvalueRef<Const<std_filesystem_path>>,
        p2: LvalueRef<Const<std_filesystem_path>>,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let p1 = p1.as_ptr() as *const std_filesystem_path;
        let p2 = p2.as_ptr() as *const std_filesystem_path;
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).path1).write((*p1).clone());
        (&raw mut (*this).path2).write((*p2).clone());
        (&raw mut (*this).what).write((*text).clone());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_filesystem_filesystem_error___state>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_filesystem_filesystem_error___state;
        std_filesystem_path::constructor_3(
            &raw mut (*this).path1,
            RvalueRef::bind(&mut (*_a0).path1),
        );
        std_filesystem_path::constructor_3(
            &raw mut (*this).path2,
            RvalueRef::bind(&mut (*_a0).path2),
        );
        (&raw mut (*this).what).write(std::mem::replace(&mut (*_a0).what, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std_filesystem_filesystem_error {
    pub __base: std_system_error,
    state_: std_shared_ptr_const_std_filesystem_filesystem_error___state_,
}
impl std_filesystem_filesystem_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_filesystem_filesystem_error>(
            c"NSt10filesystem16filesystem_errorE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std_filesystem_filesystem_error,
                __base.__base.__base
            ) as *mut std_filesystem_filesystem_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_filesystem_filesystem_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return (base_ptr!(__p, __base) as *mut std_system_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base.__base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_filesystem_filesystem_error,
                __base.__base.__base
            ) as *mut std_filesystem_filesystem_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_filesystem_filesystem_error,
                __base.__base.__base
            ) as *mut std_filesystem_filesystem_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_filesystem_filesystem_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_filesystem_filesystem_error,
                __base.__base.__base
            )
                as *const std_filesystem_filesystem_error))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_filesystem_filesystem_error>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_filesystem_filesystem_error,
            __base.__base.__base
        ) as *const std_exception))
    }
}
impl std_filesystem_filesystem_error {
    unsafe fn delete_virtual(__p: *mut std_filesystem_filesystem_error) {
        let __p = base_ptr!(__p, __base.__base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_filesystem_filesystem_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_filesystem_filesystem_error>) {
        let __p = this.as_ptr() as *mut std_filesystem_filesystem_error;
        let __p = base_ptr!(__p, __base.__base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_filesystem_filesystem_error {
    pub unsafe fn constructor_1(
        this: *mut Self,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
        mut ec: std_error_code,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_system_error::constructor_2(&raw mut (*this).__base, ec, LvalueRef::bind(what));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_77: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(__tmp_78: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(__tmp_81: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_79: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_76: std_shared_ptr_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                &raw mut (*this).state_,
                RvalueRef::bind(temporary!(__tmp_76, {
                    temporary!(
                        __tmp_77,
                        std_filesystem_path::constructor_1(&raw mut __tmp_77)
                    );
                    temporary!(
                        __tmp_78,
                        std_filesystem_path::constructor_1(&raw mut __tmp_78)
                    );
                    temporary!(
                        __tmp_79 = match (
                            temporary!(
                                __tmp_81 = std::slice::from_raw_parts(
                                    c"filesystem error: ".as_ptr(),
                                    (0..)
                                        .take_while(
                                            |&i| *(c"filesystem error: ".as_ptr()).add(i) != 0
                                        )
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            ) as *mut Vec<libc::c_char>,
                            {
                                std_runtime_error::what(LvalueRef::bind(
                                    &raw const (*this).__base.__base,
                                ))
                            },
                        ) {
                            (__tmp_80, mut __tmp_82) => {
                                {
                                    let mut __tmp2 = std::mem::replace(&mut (*__tmp_80), vec![0]);
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        __tmp_82,
                                        (0..).position(|i| *(__tmp_82).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                }
                            }
                        }
                    );
                    make_shared_53(
                        &raw mut __tmp_76,
                        RvalueRef::bind(&mut __tmp_77),
                        RvalueRef::bind(&mut __tmp_78),
                        RvalueRef::bind(&mut __tmp_79),
                    )
                })),
            )
        };
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        mut ec: std_error_code,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        let p1 = p1.as_ptr() as *const std_filesystem_path;
        std_system_error::constructor_2(&raw mut (*this).__base, ec, LvalueRef::bind(what));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_84: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(__tmp_87: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_85: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_83: std_shared_ptr_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                &raw mut (*this).state_,
                RvalueRef::bind(temporary!(__tmp_83, {
                    let _args_0: *const std_filesystem_path = p1;
                    temporary!(
                        __tmp_84,
                        std_filesystem_path::constructor_1(&raw mut __tmp_84)
                    );
                    temporary!(
                        __tmp_85 = {
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = match (
                                        temporary!(
                                            __tmp_87 = std::slice::from_raw_parts(
                                                c"filesystem error: ".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"filesystem error: "
                                                        .as_ptr())
                                                    .add(i)
                                                        != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()
                                        )
                                            as *mut Vec<libc::c_char>,
                                        {
                                            std_runtime_error::what(LvalueRef::bind(
                                                &raw const (*this).__base.__base,
                                            ))
                                        },
                                    ) {
                                        (__tmp_86, mut __tmp_88) => {
                                            let mut __tmp2 =
                                                std::mem::replace(&mut (*__tmp_86), vec![0]);
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                __tmp_88,
                                                (0..)
                                                    .position(|i| *(__tmp_88).add(i) == 0)
                                                    .unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        }
                                    };
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        c" [".as_ptr(),
                                        (0..).position(|i| *(c" [".as_ptr()).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*((std_filesystem_path::native(LvalueRef::bind(
                                        &raw const (*p1),
                                    )))
                                    .as_ptr()
                                        as *const Vec<libc::c_char>))
                                        .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c"]".as_ptr(),
                                (0..).position(|i| *(c"]".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        }
                    );
                    make_shared_54(
                        &raw mut __tmp_83,
                        LvalueRef::bind(_args_0),
                        RvalueRef::bind(&mut __tmp_84),
                        RvalueRef::bind(&mut __tmp_85),
                    )
                })),
            )
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        p2: LvalueRef<Const<std_filesystem_path>>,
        mut ec: std_error_code,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        let p1 = p1.as_ptr() as *const std_filesystem_path;
        let p2 = p2.as_ptr() as *const std_filesystem_path;
        std_system_error::constructor_2(&raw mut (*this).__base, ec, LvalueRef::bind(what));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_92: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_90: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_89: std_shared_ptr_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                &raw mut (*this).state_,
                RvalueRef::bind(temporary!(__tmp_89, {
                    let _args_0: *const std_filesystem_path = p1;
                    let _args_1: *const std_filesystem_path = p2;
                    temporary!(
                        __tmp_90 = {
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __s = {
                                            let mut __tmp2 = match (
                                                temporary!(
                                                    __tmp_92 = std::slice::from_raw_parts(
                                                        c"filesystem error: ".as_ptr(),
                                                        (0..)
                                                            .take_while(|&i| {
                                                                *(c"filesystem error: ".as_ptr())
                                                                    .add(i)
                                                                    != 0
                                                            })
                                                            .count()
                                                            + 1
                                                    )
                                                    .to_vec()
                                                )
                                                    as *mut Vec<libc::c_char>,
                                                {
                                                    std_runtime_error::what(LvalueRef::bind(
                                                        &raw const (*this).__base.__base,
                                                    ))
                                                },
                                            ) {
                                                (__tmp_91, mut __tmp_93) => {
                                                    let mut __tmp2 = std::mem::replace(
                                                        &mut (*__tmp_91),
                                                        vec![0],
                                                    );
                                                    __tmp2.pop();
                                                    __tmp2.extend_from_slice(
                                                        ::std::slice::from_raw_parts(
                                                            __tmp_93,
                                                            (0..)
                                                                .position(|i| {
                                                                    *(__tmp_93).add(i) == 0
                                                                })
                                                                .unwrap(),
                                                        ),
                                                    );
                                                    __tmp2.push(0);
                                                    __tmp2
                                                }
                                            };
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                c" [".as_ptr(),
                                                (0..)
                                                    .position(|i| *(c" [".as_ptr()).add(i) == 0)
                                                    .unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __s.append_chars(
                                            (*((std_filesystem_path::native(LvalueRef::bind(
                                                &raw const (*p1),
                                            )))
                                            .as_ptr()
                                                as *const Vec<libc::c_char>))
                                                .chars(),
                                        );
                                        __s
                                    };
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        c"] [".as_ptr(),
                                        (0..).position(|i| *(c"] [".as_ptr()).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*((std_filesystem_path::native(LvalueRef::bind(
                                        &raw const (*p2),
                                    )))
                                    .as_ptr()
                                        as *const Vec<libc::c_char>))
                                        .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c"]".as_ptr(),
                                (0..).position(|i| *(c"]".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        }
                    );
                    make_shared_55(
                        &raw mut __tmp_89,
                        LvalueRef::bind(_args_0),
                        LvalueRef::bind(_args_1),
                        RvalueRef::bind(&mut __tmp_90),
                    )
                })),
            )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std_filesystem_filesystem_error>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_filesystem_filesystem_error;
        std_system_error::constructor_8(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_9(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
    }
    pub unsafe fn path1(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_filesystem_error;
        return LvalueRef::bind(
            &(*std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .path1,
        );
    }
    pub unsafe fn path2(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_filesystem_error;
        return LvalueRef::bind(
            &(*std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .path2,
        );
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_filesystem_filesystem_error;
        return ((*std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
            LvalueRef::bind(&raw const (*this).state_),
        ))
        .what)
            .as_ptr();
    }
}
impl std_filesystem_path {
    unsafe fn __cpp2rust_decode(
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        let result: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = __return as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return,
        );
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*s).len() - 1) {
            let first: u32 = ((&(*s))[i] as u8) as u32;
            let length: usize = if (first) < (128_u32) {
                1
            } else {
                if (first) < (194_u32) {
                    0
                } else {
                    if (first) < (224_u32) {
                        2
                    } else {
                        if (first) < (240_u32) {
                            3
                        } else {
                            if (first) < (245_u32) { 4 } else { 0 }
                        }
                    }
                }
            } as usize;
            let mut c: u32 = if (length) == (1_usize) {
                first
            } else {
                (first) & ((255_u32) >> ((length).wrapping_add(1_usize)))
            };
            let mut valid: bool =
                ((length) != (0_usize)) && (((i).wrapping_add(length)) <= ((*s).len() - 1));
            {
                let mut j: usize = 1_usize;
                'loop_: while (valid) && ((j) < (length)) {
                    'for_body: {
                        let next: u32 = ((&(*s))[(i).wrapping_add(j)] as u8) as u32;
                        valid = ((next) & (192_u32)) == (128_u32);
                        c = ((c) << (6)) | ((next) & (63_u32));
                    }
                    j.prefix_inc();
                }
            }
            if (!(valid))
                || (((length) == (3_usize))
                    && (((c) < (2048_u32)) || (((c) >= (55296_u32)) && ((c) < (57344_u32)))))
                || (((length) == (4_usize)) && (((c) < (65536_u32)) || ((c) > (1114111_u32))))
            {
                {
                    temporary!(__tmp_94: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_filesystem_filesystem_error =
                                Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                            std_filesystem_filesystem_error::constructor_1(
                                __p,
                                LvalueRef::bind(temporary!(
                                    __tmp_94 = std::slice::from_raw_parts(
                                        c"Cannot convert character sequence".as_ptr(),
                                        (0..)
                                            .take_while(|&i| *(c"Cannot convert character sequence"
                                                .as_ptr())
                                            .add(i)
                                                != 0)
                                            .count()
                                            + 1
                                    )
                                    .to_vec()
                                )),
                                make_error_code_49(std_errc_illegal_byte_sequence),
                            );
                            __p
                        },
                        "filesystem_error",
                        [
                            ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                            }),
                            ("St9exception", |__p| {
                                Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                            }),
                        ],
                    )
                };
            }
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut (*result)),
                c as i32,
            );
            i = (i).wrapping_add(length);
        }
        _returned_result.release();
        return;
    }
}
pub type std_filesystem_file_type = i8;
pub const std_filesystem_file_type_none: std_filesystem_file_type = 0;
pub const std_filesystem_file_type_not_found: std_filesystem_file_type = -1;
pub const std_filesystem_file_type_regular: std_filesystem_file_type = 1;
pub const std_filesystem_file_type_directory: std_filesystem_file_type = 2;
pub const std_filesystem_file_type_symlink: std_filesystem_file_type = 3;
pub const std_filesystem_file_type_block: std_filesystem_file_type = 4;
pub const std_filesystem_file_type_character: std_filesystem_file_type = 5;
pub const std_filesystem_file_type_fifo: std_filesystem_file_type = 6;
pub const std_filesystem_file_type_socket: std_filesystem_file_type = 7;
pub const std_filesystem_file_type_unknown: std_filesystem_file_type = 8;
pub type std_filesystem_perms = u32;
pub const std_filesystem_perms_none: std_filesystem_perms = 0;
pub const std_filesystem_perms_owner_read: std_filesystem_perms = 256;
pub const std_filesystem_perms_owner_write: std_filesystem_perms = 128;
pub const std_filesystem_perms_owner_exec: std_filesystem_perms = 64;
pub const std_filesystem_perms_owner_all: std_filesystem_perms = 448;
pub const std_filesystem_perms_group_read: std_filesystem_perms = 32;
pub const std_filesystem_perms_group_write: std_filesystem_perms = 16;
pub const std_filesystem_perms_group_exec: std_filesystem_perms = 8;
pub const std_filesystem_perms_group_all: std_filesystem_perms = 56;
pub const std_filesystem_perms_others_read: std_filesystem_perms = 4;
pub const std_filesystem_perms_others_write: std_filesystem_perms = 2;
pub const std_filesystem_perms_others_exec: std_filesystem_perms = 1;
pub const std_filesystem_perms_others_all: std_filesystem_perms = 7;
pub const std_filesystem_perms_all: std_filesystem_perms = 511;
pub const std_filesystem_perms_set_uid: std_filesystem_perms = 2048;
pub const std_filesystem_perms_set_gid: std_filesystem_perms = 1024;
pub const std_filesystem_perms_sticky_bit: std_filesystem_perms = 512;
pub const std_filesystem_perms_mask: std_filesystem_perms = 4095;
pub const std_filesystem_perms_unknown: std_filesystem_perms = 65535;
pub unsafe fn operator_bitand_72(
    mut a: std_filesystem_perms,
    mut b: std_filesystem_perms,
) -> std_filesystem_perms {
    return ((a as u32) & (b as u32)) as std_filesystem_perms;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_filesystem_file_status {
    type__: std_filesystem_file_type,
    perms_: std_filesystem_perms,
}
impl std_filesystem_file_status {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut type_: std_filesystem_file_type,
        mut p: std_filesystem_perms,
    ) {
        (&raw mut (*this).type__).write(type_);
        (&raw mut (*this).perms_).write(p);
    }
    pub unsafe fn type_3(this: LvalueRef<Const<Self>>) -> std_filesystem_file_type {
        let this = this.as_ptr() as *const std_filesystem_file_status;
        return (*this).type__;
    }
    pub unsafe fn permissions_4(this: LvalueRef<Const<Self>>) -> std_filesystem_perms {
        let this = this.as_ptr() as *const std_filesystem_file_status;
        return (*this).perms_;
    }
    pub unsafe fn type_5(this: LvalueRef<Self>, mut type_: std_filesystem_file_type) {
        let this = this.as_ptr() as *mut std_filesystem_file_status;
        (*this).type__ = type_;
    }
    pub unsafe fn permissions_6(this: LvalueRef<Self>, mut p: std_filesystem_perms) {
        let this = this.as_ptr() as *mut std_filesystem_file_status;
        (*this).perms_ = p;
    }
}
impl Default for std_filesystem_file_status {
    fn default() -> Self {
        unsafe {
            std_filesystem_file_status {
                type__: std_filesystem_file_type_none,
                perms_: std_filesystem_perms_unknown,
            }
        }
    }
}
pub unsafe fn status_known_73(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        != (std_filesystem_file_type_none);
}
pub unsafe fn exists_74(mut s: std_filesystem_file_status) -> bool {
    return (status_known_73(s))
        && ((std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
            != (std_filesystem_file_type_not_found));
}
pub unsafe fn is_directory_75(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        == (std_filesystem_file_type_directory);
}
pub unsafe fn is_regular_file_76(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        == (std_filesystem_file_type_regular);
}
pub unsafe fn is_symlink_77(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        == (std_filesystem_file_type_symlink);
}
pub unsafe fn is_other_78(mut s: std_filesystem_file_status) -> bool {
    return (exists_74(s))
        && (!(is_regular_file_76(s)))
        && (!(is_directory_75(s)))
        && (!(is_symlink_77(s)));
}
pub unsafe fn __cpp2rust_set_errno_79(ec: LvalueRef<std_error_code>) {
    let ec = ec.as_ptr() as *mut std_error_code;
    std_error_code::assign(
        LvalueRef::bind(&raw mut (*ec)),
        *libcc2rs::cpp2rust_errno_unsafe(),
        LvalueRef::bind((generic_category_47()).as_ptr() as *const std_error_category),
    );
}
pub unsafe fn __cpp2rust_set_80(ec: LvalueRef<std_error_code>, mut e: std_errc) {
    let ec = ec.as_ptr() as *mut std_error_code;
    std_error_code::assign(
        LvalueRef::bind(&raw mut (*ec)),
        e as i32,
        LvalueRef::bind((generic_category_47()).as_ptr() as *const std_error_category),
    );
}
pub unsafe fn __cpp2rust_is_not_found_81(ec: LvalueRef<Const<std_error_code>>) -> bool {
    let ec = ec.as_ptr() as *const std_error_code;
    return ((std_error_code::value(LvalueRef::bind(&raw const (*ec)))) == (libc::ENOENT))
        || ((std_error_code::value(LvalueRef::bind(&raw const (*ec)))) == (libc::ENOTDIR));
}
pub unsafe fn __cpp2rust_type_82(st: LvalueRef<Const<::libc::stat>>) -> std_filesystem_file_type {
    let st = st.as_ptr() as *const ::libc::stat;
    let mode: u32 = (*st).st_mode;
    return if ((mode) & (61440_u32)) == ((32768) as u32) {
        std_filesystem_file_type_regular
    } else {
        if ((mode) & (61440_u32)) == ((16384) as u32) {
            std_filesystem_file_type_directory
        } else {
            if ((mode) & (61440_u32)) == ((8192) as u32) {
                std_filesystem_file_type_character
            } else {
                if ((mode) & (61440_u32)) == ((24576) as u32) {
                    std_filesystem_file_type_block
                } else {
                    if ((mode) & (61440_u32)) == ((4096) as u32) {
                        std_filesystem_file_type_fifo
                    } else {
                        if ((mode) & (61440_u32)) == ((40960) as u32) {
                            std_filesystem_file_type_symlink
                        } else {
                            if ((mode) & (61440_u32)) == ((49152) as u32) {
                                std_filesystem_file_type_socket
                            } else {
                                std_filesystem_file_type_unknown
                            }
                        }
                    }
                }
            }
        }
    };
}
pub unsafe fn __cpp2rust_status_83(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut follow: bool,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (if follow {
        libc::stat(
            std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
            &mut st as *mut ::libc::stat,
        )
    } else {
        libc::lstat(
            std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
            &mut st as *mut ::libc::stat,
        )
    }) != (0)
    {
        __cpp2rust_set_errno_79(LvalueRef::bind(ec));
        return {
            let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
            std_filesystem_file_status::constructor_2(
                &raw mut __v,
                if __cpp2rust_is_not_found_81(LvalueRef::bind(ec)) {
                    std_filesystem_file_type_not_found
                } else {
                    if (std_error_code::value(LvalueRef::bind(&raw const (*ec))))
                        == (libc::EOVERFLOW)
                    {
                        std_filesystem_file_type_unknown
                    } else {
                        std_filesystem_file_type_none
                    }
                },
                std_filesystem_perms_unknown,
            );
            __v
        };
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    return {
        let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
        std_filesystem_file_status::constructor_2(
            &raw mut __v,
            __cpp2rust_type_82(LvalueRef::bind(&st)),
            {
                let _a: std_filesystem_perms = (st.st_mode) as std_filesystem_perms;
                operator_bitand_72(_a, std_filesystem_perms_mask)
            },
        );
        __v
    };
}
pub unsafe fn status_84(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    return __cpp2rust_status_83(LvalueRef::bind(p), true, LvalueRef::bind(ec));
}
pub unsafe fn status_85(p: LvalueRef<Const<std_filesystem_path>>) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: std_filesystem_file_status =
        status_84(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const result)))
        == (std_filesystem_file_type_none)
    {
        {
            temporary!(__tmp_95: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_95 = std::slice::from_raw_parts(
                                c"status".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"status".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn symlink_status_86(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    return __cpp2rust_status_83(LvalueRef::bind(p), false, LvalueRef::bind(ec));
}
pub unsafe fn symlink_status_87(
    p: LvalueRef<Const<std_filesystem_path>>,
) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: std_filesystem_file_status =
        symlink_status_86(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const result)))
        == (std_filesystem_file_type_none)
    {
        {
            temporary!(__tmp_96: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_96 = std::slice::from_raw_parts(
                                c"symlink_status".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"symlink_status".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn file_size_88(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        &mut st as *mut ::libc::stat,
    )) != (0)
    {
        __cpp2rust_set_errno_79(LvalueRef::bind(ec));
        return -1_i32 as u64;
    }
    let type_: std_filesystem_file_type = __cpp2rust_type_82(LvalueRef::bind(&st));
    if (type_) != (std_filesystem_file_type_regular) {
        __cpp2rust_set_80(
            LvalueRef::bind(ec),
            if (type_) == (std_filesystem_file_type_directory) {
                std_errc_is_a_directory
            } else {
                std_errc_not_supported
            },
        );
        return -1_i32 as u64;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    return st.st_size as u64;
}
pub unsafe fn file_size_89(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: u64 = file_size_88(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_97: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_97 =
                                std::slice::from_raw_parts(
                                    c"cannot get file size".as_ptr(),
                                    (0..)
                                        .take_while(
                                            |&i| *(c"cannot get file size".as_ptr()).add(i) != 0
                                        )
                                        .count()
                                        + 1
                                )
                                .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn hard_link_count_90(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        &mut st as *mut ::libc::stat,
    )) != (0)
    {
        __cpp2rust_set_errno_79(LvalueRef::bind(ec));
        return -1_i32 as u64;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    return st.st_nlink as u64;
}
pub unsafe fn hard_link_count_91(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: u64 = hard_link_count_90(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_98: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_98 = std::slice::from_raw_parts(
                                c"cannot get link count".as_ptr(),
                                (0..)
                                    .take_while(
                                        |&i| *(c"cannot get link count".as_ptr()).add(i) != 0
                                    )
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}pub unsafe fn last_write_time_92 ( p: LvalueRef<Const<std_filesystem_path >>, ec: LvalueRef<std_error_code >, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        &mut st as *mut ::libc::stat,
    )) != (0)
    {
        __cpp2rust_set_errno_79(LvalueRef::bind(ec));
        return std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::min ( ) ;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    let since_epoch: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_99: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_100: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_99,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __tmp_99,
                    LvalueRef::bind(
                        &*(&raw const (*(&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime)
                            .cast::<::libc::timespec>())
                        .tv_sec)
                            .cast::<i64>()
                    )
                )
            );
            temporary!(
                __tmp_100,
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __tmp_100,
                    LvalueRef::bind(
                        &(*(&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime)
                            .cast::<::libc::timespec>())
                        .tv_nsec
                    )
                )
            );
            operator_add_8(
                LvalueRef::bind(&mut __tmp_99),
                LvalueRef::bind(&mut __tmp_100),
            )
        }
    };
    return {
        temporary!(__tmp_103: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_102: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_101: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_101 =   { let _a: *const std_chrono_duration_long__std_ratio_1__1000000000__  = & since_epoch ; temporary!(__tmp_102, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_102, LvalueRef::bind(temporary!(__tmp_103 = 6437664000_i64 ) )) ); operator_sub_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_102 ) , ) }   ) )) ;
            __v
        }
    };
}pub unsafe fn last_write_time_93 ( p: LvalueRef<Const<std_filesystem_path >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result : std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = last_write_time_92 ( LvalueRef ::bind ( p ) , LvalueRef ::bind ( & mut ec ) , ) ;
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_104: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_104 =
                                std::slice::from_raw_parts(
                                    c"cannot get file time".as_ptr(),
                                    (0..)
                                        .take_while(
                                            |&i| *(c"cannot get file time".as_ptr()).add(i) != 0
                                        )
                                        .count()
                                        + 1
                                )
                                .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_directory_entry {
    path_: std_filesystem_path,
    type__: std_filesystem_file_type,
}
impl std_filesystem_directory_entry {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_filesystem_path::constructor_1(&raw mut (*this).path_);
        (&raw mut (*this).type__).write(std_filesystem_file_type_none);
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_filesystem_directory_entry>) {
        let other = other.as_ptr() as *mut std_filesystem_directory_entry;
        std_filesystem_path::constructor_3(
            &raw mut (*this).path_,
            RvalueRef::bind(&mut (*other).path_),
        );
        (&raw mut (*this).type__).write((*other).type__);
    }
    pub unsafe fn constructor_4(this: *mut Self, p: LvalueRef<Const<std_filesystem_path>>) {
        let p = p.as_ptr() as *const std_filesystem_path;
        (&raw mut (*this).path_).write((*p).clone());
        (&raw mut (*this).type__).write(std_filesystem_file_type_none);
        std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        (&raw mut (*this).path_).write((*p).clone());
        (&raw mut (*this).type__).write(std_filesystem_file_type_none);
        std_filesystem_directory_entry::refresh_14(LvalueRef::bind(this), LvalueRef::bind(ec));
        if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
            std_filesystem_path::clear(LvalueRef::bind(&raw mut (*this).path_));
        }
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut type_: std_filesystem_file_type,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        (&raw mut (*this).path_).write((*p).clone());
        (&raw mut (*this).type__).write(type_);
    }
    pub unsafe fn assign_9(this: LvalueRef<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let p = p.as_ptr() as *const std_filesystem_path;
        assign!((*this).path_ = *p);
        std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this));
    }
    pub unsafe fn assign_10(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        assign!((*this).path_ = *p);
        std_filesystem_directory_entry::refresh_14(LvalueRef::bind(this), LvalueRef::bind(ec));
    }
    pub unsafe fn replace_filename_11(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let p = p.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::replace_filename(
            LvalueRef::bind(&raw mut (*this).path_),
            LvalueRef::bind(p),
        );
        std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this));
    }
    pub unsafe fn replace_filename_12(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        std_filesystem_path::replace_filename(
            LvalueRef::bind(&raw mut (*this).path_),
            LvalueRef::bind(p),
        );
        std_filesystem_directory_entry::refresh_14(LvalueRef::bind(this), LvalueRef::bind(ec));
    }
    pub unsafe fn refresh_13(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        {
            temporary!(__tmp_105: std_filesystem_file_status = ZeroInitialization::zero_init());
            (*this).type__ = std_filesystem_file_status::type_3(LvalueRef::bind(
                &(*(temporary!(__tmp_105 = symlink_status_87(LvalueRef::bind(&(*this).path_),)))),
            ))
        };
    }
    pub unsafe fn refresh_14(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        {
            temporary!(__tmp_106: std_filesystem_file_status = ZeroInitialization::zero_init());
            (*this).type__ = std_filesystem_file_status::type_3(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_106 =
                        symlink_status_86(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec),)
                ))),
            ))
        };
    }
    pub unsafe fn path(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return LvalueRef::bind(&(*this).path_);
    }
    pub unsafe fn to_pconststd_filesystem_path(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return LvalueRef::bind(&(*this).path_);
    }
    pub unsafe fn exists_17(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return exists_74(std_filesystem_directory_entry::known_status_54(
            LvalueRef::bind(this),
        ));
    }
    pub unsafe fn exists_18(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return exists_74(std_filesystem_directory_entry::known_status_55(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        ));
    }
    pub unsafe fn is_block_file_19(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_52(LvalueRef::bind(this)))
            == (std_filesystem_file_type_block);
    }
    pub unsafe fn is_block_file_20(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_53(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_block);
    }
    pub unsafe fn is_character_file_21(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_52(LvalueRef::bind(this)))
            == (std_filesystem_file_type_character);
    }
    pub unsafe fn is_character_file_22(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_53(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_character);
    }
    pub unsafe fn is_directory_23(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_52(LvalueRef::bind(this)))
            == (std_filesystem_file_type_directory);
    }
    pub unsafe fn is_directory_24(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_53(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_directory);
    }
    pub unsafe fn is_fifo_25(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_52(LvalueRef::bind(this)))
            == (std_filesystem_file_type_fifo);
    }
    pub unsafe fn is_fifo_26(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_53(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_fifo);
    }
    pub unsafe fn is_other_27(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return is_other_78(std_filesystem_directory_entry::known_status_54(
            LvalueRef::bind(this),
        ));
    }
    pub unsafe fn is_other_28(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return is_other_78(std_filesystem_directory_entry::known_status_55(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        ));
    }
    pub unsafe fn is_regular_file_29(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_52(LvalueRef::bind(this)))
            == (std_filesystem_file_type_regular);
    }
    pub unsafe fn is_regular_file_30(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_53(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_regular);
    }
    pub unsafe fn is_socket_31(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_52(LvalueRef::bind(this)))
            == (std_filesystem_file_type_socket);
    }
    pub unsafe fn is_socket_32(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_53(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_socket);
    }
    pub unsafe fn is_symlink_33(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return {
            temporary!(__tmp_107: std_filesystem_file_status = ZeroInitialization::zero_init());
            (if ((*this).type__) != (std_filesystem_file_type_none) {
                (*this).type__
            } else {
                std_filesystem_file_status::type_3(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_107 = std_filesystem_directory_entry::symlink_status_43(
                            LvalueRef::bind(this),
                        )
                    ))),
                ))
            }) == (std_filesystem_file_type_symlink)
        };
    }
    pub unsafe fn is_symlink_34(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        return {
            temporary!(__tmp_108: std_filesystem_file_status = ZeroInitialization::zero_init());
            (if ((*this).type__) != (std_filesystem_file_type_none) {
                (*this).type__
            } else {
                std_filesystem_file_status::type_3(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_108 = std_filesystem_directory_entry::symlink_status_44(
                            LvalueRef::bind(this),
                            LvalueRef::bind(ec),
                        )
                    ))),
                ))
            }) == (std_filesystem_file_type_symlink)
        };
    }
    pub unsafe fn file_size_35(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return file_size_89(LvalueRef::bind(&(*this).path_));
    }
    pub unsafe fn file_size_36(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> u64 {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return file_size_88(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }
    pub unsafe fn hard_link_count_37(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return hard_link_count_91(LvalueRef::bind(&(*this).path_));
    }
    pub unsafe fn hard_link_count_38(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> u64 {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return hard_link_count_90(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }    pub unsafe fn last_write_time_39 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return last_write_time_93(LvalueRef::bind(&(*this).path_));
    }    pub unsafe fn last_write_time_40 ( this: LvalueRef<Const<Self>> , ec: LvalueRef<std_error_code >, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return last_write_time_92(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }
    pub unsafe fn status_41(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return status_85(LvalueRef::bind(&(*this).path_));
    }
    pub unsafe fn status_42(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return status_84(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }
    pub unsafe fn symlink_status_43(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return symlink_status_87(LvalueRef::bind(&(*this).path_));
    }
    pub unsafe fn symlink_status_44(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return symlink_status_86(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_eq_14(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_ne_60(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_lt_15(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    pub unsafe fn operator_le(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_le_61(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    pub unsafe fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_gt_62(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    pub unsafe fn operator_ge(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_ge_63(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    unsafe fn has_type(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (((*this).type__) != (std_filesystem_file_type_none))
            && (((*this).type__) != (std_filesystem_file_type_symlink));
    }
    unsafe fn type_52(this: LvalueRef<Const<Self>>) -> std_filesystem_file_type {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return {
            temporary!(__tmp_109: std_filesystem_file_status = ZeroInitialization::zero_init());
            if std_filesystem_directory_entry::has_type(LvalueRef::bind(this)) {
                (*this).type__
            } else {
                std_filesystem_file_status::type_3(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_109 =
                            std_filesystem_directory_entry::status_41(LvalueRef::bind(this),)
                    ))),
                ))
            }
        };
    }
    unsafe fn type_53(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_type {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        if std_filesystem_directory_entry::has_type(LvalueRef::bind(this)) {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
            return (*this).type__;
        }
        return {
            temporary!(__tmp_110: std_filesystem_file_status = ZeroInitialization::zero_init());
            std_filesystem_file_status::type_3(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_110 = std_filesystem_directory_entry::status_42(
                        LvalueRef::bind(this),
                        LvalueRef::bind(ec),
                    )
                ))),
            ))
        };
    }
    unsafe fn known_status_54(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
            std_filesystem_file_status::constructor_2(
                &raw mut __v,
                std_filesystem_directory_entry::type_52(LvalueRef::bind(this)),
                std_filesystem_perms_unknown,
            );
            __v
        };
    }
    unsafe fn known_status_55(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return {
            let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
            std_filesystem_file_status::constructor_2(
                &raw mut __v,
                std_filesystem_directory_entry::type_53(LvalueRef::bind(this), LvalueRef::bind(ec)),
                std_filesystem_perms_unknown,
            );
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_filesystem___cpp2rust_directory {
    pub entry: std_filesystem_directory_entry,
    path_: std_filesystem_path,
    directory_: *mut ::libc::DIR,
}
impl std_filesystem___cpp2rust_directory {
    pub unsafe fn constructor_1(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut skip_permission_denied: bool,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        std_filesystem_directory_entry::constructor_1(&raw mut (*this).entry);
        (&raw mut (*this).path_).write((*p).clone());
        (&raw mut (*this).directory_).write(libc::opendir(std_filesystem_path::c_str(
            LvalueRef::bind(&raw const (*p)),
        )));
        if !(((*this).directory_).is_null()) {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
            return;
        }
        __cpp2rust_set_errno_79(LvalueRef::bind(ec));
        if (skip_permission_denied)
            && ((std_error_code::value(LvalueRef::bind(&raw const (*ec)))) == (libc::EACCES))
        {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        }
    }
    pub unsafe fn is_open(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem___cpp2rust_directory;
        return !(((*this).directory_).is_null());
    }
    pub unsafe fn advance(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *mut std_filesystem___cpp2rust_directory;
        let ec = ec.as_ptr() as *mut std_error_code;
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        'loop_: while true {
            (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
            let mut next: *const ::libc::dirent = (libc::readdir((*this).directory_)).cast_const();
            if (next).is_null() {
                if (*libcc2rs::cpp2rust_errno_unsafe()) != (0) {
                    __cpp2rust_set_errno_79(LvalueRef::bind(ec));
                }
                return false;
            }
            let mut name: Vec<libc::c_char> = {
                let mut __tmp_111 = { (*next).d_name.as_ptr() };
                std::slice::from_raw_parts(
                    __tmp_111,
                    (0..).take_while(|&i| *(__tmp_111).add(i) != 0).count() + 1,
                )
                .to_vec()
            };
            let _dtor_name = DestroyGuard::new(&raw mut name);
            if ((name) != {
                std::slice::from_raw_parts(
                    c".".as_ptr(),
                    (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }) && ((name) != {
                std::slice::from_raw_parts(
                    c"..".as_ptr(),
                    (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }) {
                {
                    temporary!(__tmp_114: std_filesystem_path = ZeroInitialization::zero_init());
                    temporary!(__tmp_113: std_filesystem_path = ZeroInitialization::zero_init());
                    temporary!(__tmp_112: std_filesystem_directory_entry = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_112,
                            std_filesystem_directory_entry::constructor_6(
                                &raw mut __tmp_112,
                                LvalueRef::bind(temporary!(__tmp_113, {
                                    let _a: *const std_filesystem_path = &(*this).path_;
                                    temporary!(
                                        __tmp_114,
                                        std_filesystem_path::constructor_5(
                                            &raw mut __tmp_114,
                                            LvalueRef::bind(&name),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    operator_div_59(
                                        &raw mut __tmp_113,
                                        LvalueRef::bind(_a),
                                        LvalueRef::bind(&mut __tmp_114),
                                    )
                                })),
                                std_filesystem___cpp2rust_directory::type_((*next).d_type,)
                            )
                        );
                        assign!((*this).entry = RvalueRef(__tmp_112))
                    }
                };
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn type_(mut t: u8) -> std_filesystem_file_type {
        'switch: {
            match { t as i32 } {
                __v if __v == ((8_u32) as i32) => {
                    return std_filesystem_file_type_regular;
                }
                __v if __v == ((4_u32) as i32) => {
                    return std_filesystem_file_type_directory;
                }
                __v if __v == ((10_u32) as i32) => {
                    return std_filesystem_file_type_symlink;
                }
                __v if __v == ((6_u32) as i32) => {
                    return std_filesystem_file_type_block;
                }
                __v if __v == ((2_u32) as i32) => {
                    return std_filesystem_file_type_character;
                }
                __v if __v == ((1_u32) as i32) => {
                    return std_filesystem_file_type_fifo;
                }
                __v if __v == ((12_u32) as i32) => {
                    return std_filesystem_file_type_socket;
                }
                _ => {
                    return std_filesystem_file_type_none;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
}
impl Destructible for std_filesystem___cpp2rust_directory {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem___cpp2rust_directory;
        if !(((*this).directory_).is_null()) {
            libc::closedir((*this).directory_);
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entry));
    }
}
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
impl std___cpp2rust_tree_node_std_filesystem_path_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<std_filesystem_path>>) {
        let args = args.as_ptr() as *const std_filesystem_path;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_tree_node_std_filesystem_path_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<std_filesystem_path>) {
        let args = args.as_ptr() as *mut std_filesystem_path;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        std_filesystem_path::constructor_3(&raw mut (*this).value, RvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tree_node_std_filesystem_path_ {
    pub __base: std___cpp2rust_tree_link,
    pub value: std_filesystem_path,
}
impl std___cpp2rust_tree_node_std_filesystem_path_ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_filesystem_path_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_filesystem_path_;
        (&raw mut (*this).__base).write((*_a0).__base);
        std_filesystem_path::constructor_3(
            &raw mut (*this).value,
            RvalueRef::bind(&mut (*_a0).value),
        );
    }
}
pub unsafe fn __cpp2rust_tree_next_94(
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
    'loop_: while (link) == ((*parent).right) {
        link = parent;
        parent = (*parent).parent;
    }
    return if ((*link).right) != (parent) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_95(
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
    'loop_: while (link) == ((*parent).left) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_96(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if (parent) == (header) {
        (*header).parent = to;
    } else if (from) == ((*parent).left) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_97(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_96(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_98(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_96(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_99(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if (parent) == (header) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if (parent) == ((*header).left) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if (parent) == ((*header).right) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = (parent) == ((*grandparent).left);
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
            if (link) == ((*parent).right) {
                __cpp2rust_tree_rotate_left_97(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_98(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_98(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_97(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_std_filesystem_path__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_filesystem_path_,
                __base
            ) as *mut std___cpp2rust_tree_node_std_filesystem_path_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_filesystem_path__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_filesystem_path__true_;
        (*this).__link_ = __cpp2rust_tree_next_94((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_filesystem_path__true_;
        let mut old: std___cpp2rust_tree_iterator_std_filesystem_path__true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_94((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = *const std_filesystem_path;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_ne_100(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_filesystem_path__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_filesystem_path__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_filesystem_path__true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_filesystem_path__true_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_filesystem_path_,
    allocator_: CxxAllocator<std_filesystem_path>,
}
impl std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<std_filesystem_path> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<std_filesystem_path>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_filesystem_path_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const std_filesystem_path  = (  * values   ).begin() ; let _last: *const std_filesystem_path  = (  * values   ).end() ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::insert_43_const_class_std_filesystem_path_ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_23 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_filesystem_path__true_, bool) , value: LvalueRef<Const<std_filesystem_path >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let value =  value.as_ptr() as *const std_filesystem_path  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_filesystem_path   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_filesystem_path   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_filesystem_path_  = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_const_class_std_filesystem_path_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_filesystem_path__true_ , value: LvalueRef<Const<std_filesystem_path >>, ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let value =  value.as_ptr() as *const std_filesystem_path  ; { return { temporary!(__tmp_115: (std___cpp2rust_tree_iterator_std_filesystem_path__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_115, std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_115 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_filesystem_path >>, ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let key =  key.as_ptr() as *const std_filesystem_path  ; return { let mut __v: std___cpp2rust_tree_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__lower_bound_81_class_std_filesystem_path ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_filesystem_path_ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; __cpp2rust_delete_21 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; if   { let _a: *const CxxAllocator<std_filesystem_path>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_filesystem_path>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_24 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_filesystem_path__true_ = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_116: std___cpp2rust_tree_iterator_std_filesystem_path__true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_filesystem_path__true_  = & position ; temporary!(__tmp_116 = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_100 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_116 ) , ) }   } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_filesystem_path__true_  = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_filesystem_path_  = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_class_std_filesystem_path ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_std_filesystem_path__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const std_filesystem_path ) )  as *mut std_filesystem_path) ) ) , ) ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_std_filesystem_path__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_filesystem_path >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_filesystem_path_, __base) as *const std___cpp2rust_tree_node_std_filesystem_path_ ) ) . value ) , ) ).as_ptr() as *const std_filesystem_path   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let key =  key.as_ptr() as *const std_filesystem_path  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_filesystem_path   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_95 ( parent , ) ;
} return if std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_filesystem_path   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_filesystem_path_ , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_filesystem_path   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_filesystem_path   ) , ) ) ;
;
;
__cpp2rust_tree_insert_99 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_filesystem_path__true_, bool) , mut node : *mut std___cpp2rust_tree_node_std_filesystem_path_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_filesystem_path   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_filesystem_path__true_ = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_filesystem_path   ) , ) ;
;
;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_filesystem_path__true_ , mut node : *mut std___cpp2rust_tree_node_std_filesystem_path_ , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; { return { temporary!(__tmp_117: (std___cpp2rust_tree_iterator_std_filesystem_path__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_117, std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_117 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_filesystem_path_, __base) as *mut std___cpp2rust_tree_node_std_filesystem_path_   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_const_class_std_filesystem_path_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_filesystem_path_, __base) as *const std___cpp2rust_tree_node_std_filesystem_path_ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_class_std_filesystem_path_ptr_0 ( this: LvalueRef<Self> , mut first : *const std_filesystem_path , mut last : *const std_filesystem_path , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; 'loop_: while   ( first ) != ( last )   { {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_filesystem_path__true_  = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(this ) , ) ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   ;
} first .prefix_inc() ;
} } unsafe fn __new_77_const_class_std_filesystem_path_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_filesystem_path >>, ) -> *mut std___cpp2rust_tree_node_std_filesystem_path_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let args =  args.as_ptr() as *const std_filesystem_path  ; return __cpp2rust_new_node_16 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_filesystem_path >, ) -> *mut std___cpp2rust_tree_node_std_filesystem_path_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let args =  args.as_ptr() as *mut std_filesystem_path  ; return __cpp2rust_new_node_18 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let key =  key.as_ptr() as *const std_filesystem_path  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_filesystem_path   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<std_filesystem_path>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<std_filesystem_path>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<std_filesystem_path>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_filesystem_path>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_25 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<std_filesystem_path>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<std_filesystem_path>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ { pub __base : std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ , }
impl
    std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__
{
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ >>,
    ) {
        let _a0 =  _a0.as_ptr() as *const std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__  ;
        std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__  ;
        std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<std_filesystem_path>>,
    ) {
        let __a0 = __a0.as_ptr() as *mut CxxInitializerList<std_filesystem_path>;
        std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ { pub __base : std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ , }
impl std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__  ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__  ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<std_filesystem_path> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_filesystem_path_ >>, __a3: LvalueRef<Const<std_equal_to_std_filesystem_path_ >>, __a4: LvalueRef<Const<CxxAllocator<std_filesystem_path> >>, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<std_filesystem_path>  ; let __a2 =  __a2.as_ptr() as *const std_hash_std_filesystem_path_  ; let __a3 =  __a3.as_ptr() as *const std_equal_to_std_filesystem_path_  ; let __a4 =  __a4.as_ptr() as *const CxxAllocator<std_filesystem_path>  ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
} }
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_119: [ *const libc::c_char ; 32] = ZeroInitialization::zero_init());
        temporary!(__tmp_118: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*const libc::c_char> = temporary!(
            __tmp_118 = CxxInitializerList::new(
                temporary!(
                    __tmp_119 = [
                        c"".as_ptr(),
                        c"/".as_ptr(),
                        c"a".as_ptr(),
                        c"/a".as_ptr(),
                        c"a/".as_ptr(),
                        c"a/b".as_ptr(),
                        c"/a/b/c.txt".as_ptr(),
                        c"a//b".as_ptr(),
                        c"//a//b//".as_ptr(),
                        c"..".as_ptr(),
                        c".".as_ptr(),
                        c"a/..".as_ptr(),
                        c"a/../".as_ptr(),
                        c"a/./b/../c".as_ptr(),
                        c"../a".as_ptr(),
                        c"../../a/b/..".as_ptr(),
                        c"/..".as_ptr(),
                        c"/../a".as_ptr(),
                        c"./".as_ptr(),
                        c"./a".as_ptr(),
                        c"a/b/../..".as_ptr(),
                        c"a/b/../../..".as_ptr(),
                        c".bashrc".as_ptr(),
                        c"a.".as_ptr(),
                        c"a.b.c".as_ptr(),
                        c"..a".as_ptr(),
                        c"dir.d/file".as_ptr(),
                        c"dir/.hidden.txt".as_ptr(),
                        c"a/b/.".as_ptr(),
                        c"/a/b/../".as_ptr(),
                        c"a/../..".as_ptr(),
                        c"../".as_ptr(),
                    ]
                ) as *const *const libc::c_char,
                32
            )
        );
        let mut __begin1: *const *const libc::c_char = (*__range1).begin();
        let mut __end1: *const *const libc::c_char = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut s: *const libc::c_char = *__begin1;
            object!(
                p,
                std_filesystem_path::constructor_7(s, std_filesystem_path_format_auto_format)
            );
            {
                temporary!(__tmp_136: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_137: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_138: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_139: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_140: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_141: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_142: std_filesystem_path = ZeroInitialization::zero_init());
                match (match (match (match (match (match (match (match (match ((({
                    let _os: *mut Stream = &mut (*match ((({
                        let _os: *mut Stream = &mut (*match ((({
                            let _os: *mut Stream = &mut (*match ((({
                                let _os: *mut Stream = &mut (*match ((({
                                    let _os: *mut Stream = &mut (*match ((({
                                        let _os: *mut Stream = &mut (*match ((({
                                            let _os: *mut Stream = &mut (*match ({
                                                {
                                                    (*libcc2rs::cout_unsafe())
                                                        .put('[' as libc::c_char);
                                                };
                                                {
                                                    (*libcc2rs::cout_unsafe())
                                                        .put_c_str((s) as *const libc::c_char);
                                                    &raw mut (*libcc2rs::cout_unsafe())
                                                }
                                            }
                                                as *mut Stream,)
                                            {
                                                (__tmp_135,) => {
                                                    (*__tmp_135).put_c_str(
                                                        (c"] root=".as_ptr())
                                                            as *const libc::c_char,
                                                    );
                                                    &mut (*__tmp_135)
                                                }
                                            });
                                            temporary!(
                                                __tmp_136,
                                                std_filesystem_path::root_path(
                                                    LvalueRef::bind(&raw const p),
                                                    &raw mut __tmp_136,
                                                )
                                            );
                                            operator_shl_64(
                                                LvalueRef::bind(_os),
                                                LvalueRef::bind(&mut __tmp_136),
                                            )
                                        })
                                        .as_ptr()
                                            as *mut Stream)
                                            as *mut Stream,)
                                        {
                                            (__tmp_134,) => {
                                                (*__tmp_134).put_c_str(
                                                    (c" rel=".as_ptr()) as *const libc::c_char,
                                                );
                                                &mut (*__tmp_134)
                                            }
                                        });
                                        temporary!(
                                            __tmp_137,
                                            std_filesystem_path::relative_path(
                                                LvalueRef::bind(&raw const p),
                                                &raw mut __tmp_137,
                                            )
                                        );
                                        operator_shl_64(
                                            LvalueRef::bind(_os),
                                            LvalueRef::bind(&mut __tmp_137),
                                        )
                                    })
                                    .as_ptr()
                                        as *mut Stream)
                                        as *mut Stream,)
                                    {
                                        (__tmp_133,) => {
                                            (*__tmp_133).put_c_str(
                                                (c" parent=".as_ptr()) as *const libc::c_char,
                                            );
                                            &mut (*__tmp_133)
                                        }
                                    });
                                    temporary!(
                                        __tmp_138,
                                        std_filesystem_path::parent_path(
                                            LvalueRef::bind(&raw const p),
                                            &raw mut __tmp_138,
                                        )
                                    );
                                    operator_shl_64(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_138),
                                    )
                                })
                                .as_ptr()
                                    as *mut Stream)
                                    as *mut Stream,)
                                {
                                    (__tmp_132,) => {
                                        (*__tmp_132)
                                            .put_c_str((c" name=".as_ptr()) as *const libc::c_char);
                                        &mut (*__tmp_132)
                                    }
                                });
                                temporary!(
                                    __tmp_139,
                                    std_filesystem_path::filename(
                                        LvalueRef::bind(&raw const p),
                                        &raw mut __tmp_139,
                                    )
                                );
                                operator_shl_64(
                                    LvalueRef::bind(_os),
                                    LvalueRef::bind(&mut __tmp_139),
                                )
                            })
                            .as_ptr()
                                as *mut Stream)
                                as *mut Stream,)
                            {
                                (__tmp_131,) => {
                                    (*__tmp_131)
                                        .put_c_str((c" stem=".as_ptr()) as *const libc::c_char);
                                    &mut (*__tmp_131)
                                }
                            });
                            temporary!(
                                __tmp_140,
                                std_filesystem_path::stem(
                                    LvalueRef::bind(&raw const p),
                                    &raw mut __tmp_140,
                                )
                            );
                            operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_140))
                        })
                        .as_ptr()
                            as *mut Stream)
                            as *mut Stream,)
                        {
                            (__tmp_130,) => {
                                (*__tmp_130).put_c_str((c" ext=".as_ptr()) as *const libc::c_char);
                                &mut (*__tmp_130)
                            }
                        });
                        temporary!(
                            __tmp_141,
                            std_filesystem_path::extension(
                                LvalueRef::bind(&raw const p),
                                &raw mut __tmp_141,
                            )
                        );
                        operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_141))
                    })
                    .as_ptr()
                        as *mut Stream)
                        as *mut Stream,)
                    {
                        (__tmp_129,) => {
                            (*__tmp_129).put_c_str((c" norm=".as_ptr()) as *const libc::c_char);
                            &mut (*__tmp_129)
                        }
                    });
                    temporary!(
                        __tmp_142,
                        std_filesystem_path::lexically_normal(
                            LvalueRef::bind(&raw const p),
                            &raw mut __tmp_142,
                        )
                    );
                    operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_142))
                })
                .as_ptr()
                    as *mut Stream)
                    as *mut Stream,)
                {
                    (__tmp_128,) => {
                        (*__tmp_128).put(' ' as libc::c_char);
                        &raw mut (*__tmp_128)
                    }
                }
                    as *mut Stream,)
                {
                    (__tmp_127,) => {
                        (*__tmp_127).put(std_filesystem_path::is_absolute(LvalueRef::bind(
                            &raw const p,
                        )));
                        &raw mut (*__tmp_127)
                    }
                } as *mut Stream,)
                {
                    (__tmp_126,) => {
                        (*__tmp_126).put(std_filesystem_path::has_root_directory(LvalueRef::bind(
                            &raw const p,
                        )));
                        &raw mut (*__tmp_126)
                    }
                } as *mut Stream,)
                {
                    (__tmp_125,) => {
                        (*__tmp_125).put(std_filesystem_path::has_relative_path(LvalueRef::bind(
                            &raw const p,
                        )));
                        &raw mut (*__tmp_125)
                    }
                } as *mut Stream,)
                {
                    (__tmp_124,) => {
                        (*__tmp_124).put(std_filesystem_path::has_parent_path(LvalueRef::bind(
                            &raw const p,
                        )));
                        &raw mut (*__tmp_124)
                    }
                } as *mut Stream,)
                {
                    (__tmp_123,) => {
                        (*__tmp_123).put(std_filesystem_path::has_filename(LvalueRef::bind(
                            &raw const p,
                        )));
                        &raw mut (*__tmp_123)
                    }
                } as *mut Stream,)
                {
                    (__tmp_122,) => {
                        (*__tmp_122)
                            .put(std_filesystem_path::has_stem(LvalueRef::bind(&raw const p)));
                        &raw mut (*__tmp_122)
                    }
                } as *mut Stream,)
                {
                    (__tmp_121,) => {
                        (*__tmp_121).put(std_filesystem_path::has_extension(LvalueRef::bind(
                            &raw const p,
                        )));
                        &raw mut (*__tmp_121)
                    }
                } as *mut Stream,)
                {
                    (__tmp_120,) => {
                        (*__tmp_120).put_c_str((c" {".as_ptr()) as *const libc::c_char);
                    }
                }
            };
            {
                object!(__begin2, std_filesystem_path_iterator, |__begin2| {
                    std_filesystem_path::begin(LvalueRef::bind(&raw const p), __begin2)
                });
                object!(__end2, std_filesystem_path_iterator, |__end2| {
                    std_filesystem_path::end(LvalueRef::bind(&raw const p), __end2)
                });
                'loop_: while {
                    let _a: *const std_filesystem_path_iterator = &__begin2;
                    operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(&__end2))
                } {
                    'for_body: {
                        let e: *const std_filesystem_path =
                            &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                &raw const __begin2,
                            )))
                            .as_ptr()
                                as *const std_filesystem_path));
                        {
                            temporary!(__tmp_143: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            {
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                                        &(*temporary!(
                                            __tmp_143,
                                            std_filesystem_path::string(
                                                LvalueRef::bind(&raw const (*e)),
                                                &raw mut __tmp_143,
                                            )
                                        )),
                                    ));
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put('|' as libc::c_char);
                                }
                            }
                        };
                    }
                    std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(
                        &raw mut __begin2,
                    ));
                }
            }
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c"}".as_ptr()) as *const libc::c_char);
            };
            object!(it, std_filesystem_path_iterator, |it| {
                std_filesystem_path::end(LvalueRef::bind(&raw const p), it)
            });
            'loop_: while {
                temporary!(__tmp_144: std_filesystem_path_iterator = ZeroInitialization::zero_init());
                {
                    let _a: *const std_filesystem_path_iterator = &it;
                    temporary!(
                        __tmp_144,
                        std_filesystem_path::begin(
                            LvalueRef::bind(&raw const p),
                            &raw mut __tmp_144,
                        )
                    );
                    operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_144))
                }
            } {
                std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind(&raw mut it));
                {
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                            &(*((std_filesystem_path::native(LvalueRef::bind(
                                &raw const (*std_filesystem_path_iterator::operator_arrow(
                                    LvalueRef::bind(&raw const it),
                                )),
                            )))
                            .as_ptr() as *const Vec<libc::c_char>)),
                        ));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(';' as libc::c_char);
                    }
                };
            }
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            };
        }
    }
    let mut all: [*const libc::c_char; 8] = [
        c"".as_ptr(),
        c"/".as_ptr(),
        c"a".as_ptr(),
        c"a/".as_ptr(),
        c"/b".as_ptr(),
        c"b/c".as_ptr(),
        c"../x".as_ptr(),
        c".".as_ptr(),
    ];
    {
        let mut __begin1: *mut *const libc::c_char = all.as_mut_ptr();
        let mut __end1: *mut *const libc::c_char = all.as_mut_ptr().offset((8_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut a: *const libc::c_char = *__begin1;
            {
                let mut __begin2: *mut *const libc::c_char = all.as_mut_ptr();
                let mut __end2: *mut *const libc::c_char =
                    all.as_mut_ptr().offset((8_i64) as isize);
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let mut b: *const libc::c_char = *__begin2;
                    object!(
                        x,
                        std_filesystem_path::constructor_7(
                            a,
                            std_filesystem_path_format_auto_format
                        )
                    );
                    object!(
                        y,
                        std_filesystem_path::constructor_7(
                            b,
                            std_filesystem_path_format_auto_format
                        )
                    );
                    {
                        temporary!(__tmp_149: std_filesystem_path = ZeroInitialization::zero_init());
                        temporary!(__tmp_150: std_filesystem_path = ZeroInitialization::zero_init());
                        temporary!(__tmp_151: std_filesystem_path = ZeroInitialization::zero_init());
                        match ((({
                            let _os: *mut Stream = &mut (*(({
                                let _os: *mut Stream = &mut (*match (match (match ((({
                                    let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                                    temporary!(__tmp_149, {
                                        let _a: *const std_filesystem_path = &x;
                                        operator_div_59(
                                            &raw mut __tmp_149,
                                            LvalueRef::bind(_a),
                                            LvalueRef::bind(&y),
                                        )
                                    });
                                    operator_shl_64(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_149),
                                    )
                                })
                                .as_ptr()
                                    as *mut Stream)
                                    as *mut Stream,)
                                {
                                    (__tmp_148,) => {
                                        (*__tmp_148).put(
                                            (std_filesystem_path::compare_58(
                                                LvalueRef::bind(&raw const x),
                                                LvalueRef::bind(&y),
                                            )) < (0),
                                        );
                                        &raw mut (*__tmp_148)
                                    }
                                }
                                    as *mut Stream,)
                                {
                                    (__tmp_147,) => {
                                        (*__tmp_147).put({
                                            let _a: *const std_filesystem_path = &x;
                                            operator_eq_14(LvalueRef::bind(_a), LvalueRef::bind(&y))
                                        });
                                        &raw mut (*__tmp_147)
                                    }
                                }
                                    as *mut Stream,)
                                {
                                    (__tmp_146,) => {
                                        (*__tmp_146).put({
                                            let _a: *const std_filesystem_path = &x;
                                            operator_lt_15(LvalueRef::bind(_a), LvalueRef::bind(&y))
                                        });
                                        &mut (*__tmp_146)
                                    }
                                });
                                temporary!(
                                    __tmp_150,
                                    std_filesystem_path::lexically_relative(
                                        LvalueRef::bind(&raw const x),
                                        &raw mut __tmp_150,
                                        LvalueRef::bind(&y),
                                    )
                                );
                                operator_shl_64(
                                    LvalueRef::bind(_os),
                                    LvalueRef::bind(&mut __tmp_150),
                                )
                            })
                            .as_ptr()
                                as *mut Stream));
                            temporary!(
                                __tmp_151,
                                std_filesystem_path::lexically_proximate(
                                    LvalueRef::bind(&raw const x),
                                    &raw mut __tmp_151,
                                    LvalueRef::bind(&y),
                                )
                            );
                            operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_151))
                        })
                        .as_ptr() as *mut Stream) as *mut Stream,)
                        {
                            (__tmp_145,) => {
                                (*__tmp_145).put(' ' as libc::c_char);
                            }
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    };
                }
            }
        }
    }
    object!(
        p,
        std_filesystem_path::constructor_7(
            c"/usr/lib/foo.tar.gz".as_ptr(),
            std_filesystem_path_format_auto_format
        )
    );
    {
        temporary!(__tmp_153: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_154: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_155: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_156: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_157: std_filesystem_path = ZeroInitialization::zero_init());
        match ((({
            let _os: *mut Stream = &mut (*(({
                let _os: *mut Stream = &mut (*(({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream = &mut (*(({
                            let _os: *mut Stream = &mut (*(({
                                let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                                operator_shl_64(
                                    LvalueRef::bind(_os),
                                    LvalueRef::bind(
                                        ({
                                            let __object = &raw mut p;
                                            temporary!(
                                                __tmp_153,
                                                std_filesystem_path::constructor_7(
                                                    &raw mut __tmp_153,
                                                    c".xz".as_ptr(),
                                                    std_filesystem_path_format_auto_format
                                                )
                                            );
                                            std_filesystem_path::replace_extension(
                                                LvalueRef::bind(__object),
                                                LvalueRef::bind(&mut __tmp_153),
                                            )
                                        })
                                        .as_ptr()
                                            as *mut std_filesystem_path,
                                    ),
                                )
                            })
                            .as_ptr()
                                as *mut Stream));
                            let _p: *const std_filesystem_path = ({
                                let __object = &raw mut p;
                                temporary!(
                                    __tmp_154,
                                    std_filesystem_path::constructor_7(
                                        &raw mut __tmp_154,
                                        c"zip".as_ptr(),
                                        std_filesystem_path_format_auto_format
                                    )
                                );
                                std_filesystem_path::replace_extension(
                                    LvalueRef::bind(__object),
                                    LvalueRef::bind(&mut __tmp_154),
                                )
                            })
                            .as_ptr()
                                as *mut std_filesystem_path;
                            operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(_p))
                        })
                        .as_ptr()
                            as *mut Stream));
                        let _p: *const std_filesystem_path = ({
                            temporary!(
                                __tmp_155,
                                std_filesystem_path::constructor_1(&raw mut __tmp_155)
                            );
                            std_filesystem_path::replace_extension(
                                LvalueRef::bind(&raw mut p),
                                LvalueRef::bind(&mut __tmp_155),
                            )
                        })
                        .as_ptr()
                            as *mut std_filesystem_path;
                        operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path = ({
                        let __object = &raw mut p;
                        temporary!(
                            __tmp_156,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_156,
                                c"bar".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        std_filesystem_path::replace_filename(
                            LvalueRef::bind(__object),
                            LvalueRef::bind(&mut __tmp_156),
                        )
                    })
                    .as_ptr()
                        as *mut std_filesystem_path;
                    operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream));
                let _p: *const std_filesystem_path =
                    (std_filesystem_path::remove_filename(LvalueRef::bind(&raw mut p))).as_ptr()
                        as *mut std_filesystem_path;
                operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(_p))
            })
            .as_ptr() as *mut Stream));
            let _p: *const std_filesystem_path = ({
                let __object = &raw mut p;
                temporary!(
                    __tmp_157,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_157,
                        c"z".as_ptr(),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::replace_filename(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_157),
                )
            })
            .as_ptr() as *mut std_filesystem_path;
            operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(_p))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_152,) => {
                (*__tmp_152).put('\n' as libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_158: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_159: std_filesystem_path = ZeroInitialization::zero_init());
        std_filesystem_path::operator_add_assign_34(
            LvalueRef::bind(
                &raw mut (*(({
                    let __object = &raw mut (*(({
                        let __object = &raw mut p;
                        temporary!(
                            __tmp_158,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_158,
                                c"x".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        std_filesystem_path::append(
                            LvalueRef::bind(__object),
                            LvalueRef::bind(&mut __tmp_158),
                        )
                    })
                    .as_ptr()
                        as *mut std_filesystem_path));
                    temporary!(
                        __tmp_159,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_159,
                            c".c".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    std_filesystem_path::concat(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(&mut __tmp_159),
                    )
                })
                .as_ptr() as *mut std_filesystem_path)),
            ),
            'c' as libc::c_char,
        )
    };
    {
        temporary!(__tmp_161: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_160: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_160,
                std_filesystem_path::constructor_4(
                    &raw mut __tmp_160,
                    RvalueRef::bind(temporary!(
                        __tmp_161 = std::slice::from_raw_parts(
                            c"y".as_ptr(),
                            (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
                    std_filesystem_path_format_auto_format
                )
            );
            std_filesystem_path::operator_div_assign(
                LvalueRef::bind(&raw mut p),
                LvalueRef::bind(&mut __tmp_160),
            )
        }
    };
    std_filesystem_path::operator_add_assign_32(LvalueRef::bind(&raw mut p), {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut __v,
            c"zz".as_ptr(),
        );
        __v
    });
    {
        temporary!(__tmp_164: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (match ((({
            let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(&p))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_163,) => {
                (*__tmp_163).put(
                    ((*temporary!(
                        __tmp_164,
                        std_filesystem_path::string(
                            LvalueRef::bind(&raw const p),
                            &raw mut __tmp_164,
                        )
                    ))
                    .len()
                        - 1) as u64,
                );
                &raw mut (*__tmp_163)
            }
        } as *mut Stream,)
        {
            (__tmp_162,) => {
                (*__tmp_162).put('\n' as libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_166: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_167: std_filesystem_path = ZeroInitialization::zero_init());
        match ((({
            let _os: *mut Stream = &mut (*(({
                let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                temporary!(
                    __tmp_166,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_166,
                        c"a\"b\\c".as_ptr(),
                        std_filesystem_path_format_auto_format
                    )
                );
                operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_166))
            })
            .as_ptr() as *mut Stream));
            temporary!(
                __tmp_167,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_167,
                    c"sp ace".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_167))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_165,) => {
                (*__tmp_165).put('\n' as libc::c_char);
            }
        }
    };
    object!(set,  std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__  , |set| { temporary!(__tmp_169: [ std_filesystem_path ; 5] = ZeroInitialization::zero_init());temporary!(__tmp_168: CxxInitializerList<std_filesystem_path> = ZeroInitialization::zero_init());std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__::constructor_11(set, ParameterObject::bind(temporary!(__tmp_168 = CxxInitializerList::new(  temporary!(__tmp_169, { std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_169)[0], c"b" .as_ptr() , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_169)[1], c"a/b" .as_ptr() , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_169)[2], c"a" .as_ptr() , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_169)[3], c"/a" .as_ptr() , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_169)[4], c"a/b/" .as_ptr() , std_filesystem_path_format_auto_format ) ;
} )  as *const std_filesystem_path   , 5) )) )  });
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_filesystem_path__true_ = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::begin_18 ( LvalueRef::bind(&raw mut set . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_filesystem_path__true_ = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(&raw mut set . __base ) , ) ;
        'loop_: while {
            let _a: *const std___cpp2rust_tree_iterator_std_filesystem_path__true_ = &__begin1;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let q: *const std_filesystem_path =
                    &(*((std___cpp2rust_tree_iterator_std_filesystem_path__true_::operator_deref(
                        LvalueRef::bind(&raw const __begin1),
                    ))
                    .as_ptr() as *const std_filesystem_path));
                match ((({
                    let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                    operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(q))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_170,) => {
                        (*__tmp_170).put(' ' as libc::c_char);
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_filesystem_path__true_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
    object!(us,  std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__  , |us| { temporary!(__tmp_172: [ std_filesystem_path ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_171: CxxInitializerList<std_filesystem_path> = ZeroInitialization::zero_init());temporary!(__tmp_173: std_hash_std_filesystem_path_ = ZeroInitialization::zero_init());temporary!(__tmp_174: std_equal_to_std_filesystem_path_ = ZeroInitialization::zero_init());temporary!(__tmp_175: CxxAllocator<std_filesystem_path> = ZeroInitialization::zero_init());std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__::constructor_13(us, ParameterObject::bind(temporary!(__tmp_171 = CxxInitializerList::new(  temporary!(__tmp_172, { std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_172)[0], c"x" .as_ptr() , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_172)[1], c"y" .as_ptr() , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_172)[2], c"x" .as_ptr() , std_filesystem_path_format_auto_format ) ;
} )  as *const std_filesystem_path   , 3) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_173 = <std_hash_std_filesystem_path_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_174 = <std_equal_to_std_filesystem_path_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_175 = CxxAllocator::zero_init() ) ))  });
    {
        temporary!(__tmp_179: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_180: std_hash_std_filesystem_path_ = ZeroInitialization::zero_init());
        temporary!(__tmp_181: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_182: std_filesystem_path = ZeroInitialization::zero_init());
        {
            match (match ({
                let mut __tmp_178 = {
                    std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::size ( LvalueRef::bind(&raw const us . __base ) , ) as u64
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_178);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_177,) => {
                    (  * __tmp_177   ).put(   ( { let __object = &raw const us . __base ; temporary!(__tmp_179, std_filesystem_path::constructor_7(&raw mut __tmp_179, c"y" .as_ptr() , std_filesystem_path_format_auto_format ) ); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::count ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_179 ) , ) } ) as u64    );
                    &raw mut (*__tmp_177)
                }
            } as *mut Stream,)
            {
                (__tmp_176,) => {
                    (*__tmp_176).put(
                        ({
                            let __object = &(*(temporary!(
                                __tmp_180 = <std_hash_std_filesystem_path_>::default()
                            )));
                            temporary!(
                                __tmp_181,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_181,
                                    c"a//b".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std_hash_std_filesystem_path_::operator_call(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(&mut __tmp_181),
                            )
                        }) == ({
                            temporary!(
                                __tmp_182,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_182,
                                    c"a/b".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            hash_value_13(LvalueRef::bind(&mut __tmp_182))
                        }),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(str, Vec<libc::c_char>, |str| {
        std_filesystem_path::to_Veclibcc_char(LvalueRef::bind(&raw const p), str)
    });
    let mut cs: *const libc::c_char = std_filesystem_path::c_str(LvalueRef::bind(&raw const p));
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&str));
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((cs) as *const libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        q,
        std_filesystem_path::constructor_3(RvalueRef::bind(&mut p))
    );
    match ((({
        let _os: *mut Stream =
            &mut (*match ({ std_filesystem_path::empty(LvalueRef::bind(&raw const p)) },) {
                (mut __tmp_184,) => {
                    (*libcc2rs::cout_unsafe()).put(__tmp_184);
                    &mut (*libcc2rs::cout_unsafe())
                }
            });
        operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(&q))
    })
    .as_ptr() as *mut Stream) as *mut Stream,)
    {
        (__tmp_183,) => {
            (*__tmp_183).put('\n' as libc::c_char);
        }
    };
    swap_71(LvalueRef::bind(&mut p), LvalueRef::bind(&mut q));
    match ((({
        let _os: *mut Stream = &mut (*(({
            let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(&p))
        })
        .as_ptr() as *mut Stream));
        operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(&q))
    })
    .as_ptr() as *mut Stream) as *mut Stream,)
    {
        (__tmp_185,) => {
            (*__tmp_185).put('\n' as libc::c_char);
        }
    };
    let mut is: Stream = {
        temporary!(__tmp_186: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_186 = std::slice::from_raw_parts(
                        c"\"quoted \\\" name\" plain".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"\"quoted \\\" name\" plain".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_is = DestroyGuard::new(&raw mut is);
    object!(r1, std_filesystem_path::constructor_1());
    object!(r2, std_filesystem_path::constructor_1());
    {
        let _is: *mut Stream = &mut (*(({
            let _is: *mut Stream = &mut is;
            operator_shr_65(LvalueRef::bind(_is), LvalueRef::bind(&mut r1))
        })
        .as_ptr() as *mut Stream));
        operator_shr_65(LvalueRef::bind(_is), LvalueRef::bind(&mut r2))
    };
    match ((({
        let _os: *mut Stream = &mut (*(({
            let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(&r1))
        })
        .as_ptr() as *mut Stream));
        operator_shl_64(LvalueRef::bind(_os), LvalueRef::bind(&r2))
    })
    .as_ptr() as *mut Stream) as *mut Stream,)
    {
        (__tmp_187,) => {
            (*__tmp_187).put('\n' as libc::c_char);
        }
    };
    object!(parts, CxxVector<std_filesystem_path>, |parts| {
        temporary!(__tmp_188: std_filesystem_path_iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_189: std_filesystem_path_iterator = ZeroInitialization::zero_init());
        {
            Constructor::construct(parts, ());
            let mut __pos = (*(parts)).end();
            CxxVector::<std_filesystem_path, CxxAllocator<std_filesystem_path>>::insert_iterators(
                (parts).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(
                    __tmp_188,
                    std_filesystem_path::begin(LvalueRef::bind(&raw const p), &raw mut __tmp_188,)
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_189,
                    std_filesystem_path::end(LvalueRef::bind(&raw const p), &raw mut __tmp_189,)
                ))
                .bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_191: std_filesystem_path_iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_192: std_filesystem_path_iterator = ZeroInitialization::zero_init());
        {
            match ({
                (*libcc2rs::cout_unsafe()).put(((parts).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_190,) => {
                    (*__tmp_190).put(
                        ({
                            temporary!(
                                __tmp_191,
                                std_filesystem_path::begin(
                                    LvalueRef::bind(&raw const p),
                                    &raw mut __tmp_191,
                                )
                            );
                            temporary!(
                                __tmp_192,
                                std_filesystem_path::end(
                                    LvalueRef::bind(&raw const p),
                                    &raw mut __tmp_192,
                                )
                            );
                            distance_101(
                                ParameterObject::bind(&mut __tmp_191),
                                ParameterObject::bind(&mut __tmp_192),
                            )
                        }) as i64,
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_195: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_196: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_198: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_197: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_194 = {
                    {
                        temporary!(
                            __tmp_195,
                            std_filesystem_path::constructor_8(
                                &raw mut __tmp_195,
                                [119 as i32, 233 as i32, 0 as i32,].as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_196,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_196,
                                c"w\xc3\xa9".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        operator_eq_14(
                            LvalueRef::bind(&mut __tmp_195),
                            LvalueRef::bind(&mut __tmp_196),
                        )
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_194);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_193,) => {
                    (  * __tmp_193   ).put(   std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(& ( * (temporary!(__tmp_197, std_filesystem_path::wstring ( LvalueRef::bind(& ( * (temporary!(__tmp_198, std_filesystem_path::constructor_7(&raw mut __tmp_198, c"w\xc3\xa9" .as_ptr() , std_filesystem_path_format_auto_format ) ) ) ) ) , &raw mut __tmp_197 , ) ) ) ) ) , ) as u64    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    if {
        temporary!(__tmp_199: std_filesystem_path = ZeroInitialization::zero_init());
        (std_filesystem_path::has_extension(LvalueRef::bind(&raw const p)))
            && ({
                let _a: *const std_filesystem_path = &p;
                temporary!(
                    __tmp_199,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_199,
                        c"foo".as_ptr(),
                        std_filesystem_path_format_auto_format
                    )
                );
                operator_ne_60(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_199))
            })
    } {
        libc::puts(c"ok".as_ptr());
    }
    0
}
pub unsafe fn distance_between_102(
    first: ParameterObject<std_filesystem_path_iterator>,
    last: ParameterObject<std_filesystem_path_iterator>,
    mut _a2: InputIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut std_filesystem_path_iterator;
    let last = last.as_ptr() as *mut std_filesystem_path_iterator;
    let mut n: isize = 0_isize;
    'loop_: while {
        let _a: *const std_filesystem_path_iterator = first;
        operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(last))
    } {
        'for_body: {
            n.prefix_inc();
        }
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut (*first)));
    }
    return n;
}
pub unsafe fn distance_101(
    first: ParameterObject<std_filesystem_path_iterator>,
    last: ParameterObject<std_filesystem_path_iterator>,
) -> isize {
    let first = first.as_ptr() as *mut std_filesystem_path_iterator;
    let last = last.as_ptr() as *mut std_filesystem_path_iterator;
    return {
        temporary!(__tmp_200: std_filesystem_path_iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_201: std_filesystem_path_iterator = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_200 = (*first).clone());
            temporary!(__tmp_201 = (*last).clone());
            distance_between_102(
                ParameterObject::bind(&mut __tmp_200),
                ParameterObject::bind(&mut __tmp_201),
                InputIteratorTag,
            )
        }
    };
}
pub unsafe fn allocator_allocate_103(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_104(
    self_: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_filesystem_path {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_filesystem_path>;
    return <CxxAllocator<std_filesystem_path> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_105(
    self_: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    let self_ =
        self_.as_ptr() as *mut CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    return <CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_max_size_106(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_107(
    _a0: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std_filesystem_path>() as u64) as usize;
}
pub unsafe fn allocator_max_size_108(
    _a0: LvalueRef<Const<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>>,
) -> usize {
    let _a0 =
        _a0.as_ptr() as *const CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<std_shared_ptr_std_filesystem___cpp2rust_directory_>() as u64,
    ) as usize;
}
pub unsafe fn allocator_construct_109(
    _a0: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut object: *mut std_filesystem_path,
    args: LvalueRef<Const<std_filesystem_path>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_filesystem_path>;
    let args = args.as_ptr() as *const std_filesystem_path;
    {
        let __p: *mut std_filesystem_path = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_110(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_111(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut object: *mut std_shared_ptr_std_filesystem___cpp2rust_directory_,
    args: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    let args = args.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    {
        let __p: *mut std_shared_ptr_std_filesystem___cpp2rust_directory_ =
            (object as *mut ::libc::c_void).cast();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_9(
            __p,
            LvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_112(
    _a0: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut object: *mut std_filesystem_path,
    args: RvalueRef<std_filesystem_path>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_filesystem_path>;
    let args = args.as_ptr() as *mut std_filesystem_path;
    {
        let __p: *mut std_filesystem_path = (object as *mut ::libc::c_void).cast();
        std_filesystem_path::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_113(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_construct_114(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut object: *mut std_shared_ptr_std_filesystem___cpp2rust_directory_,
    args: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    let args = args.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
    {
        let __p: *mut std_shared_ptr_std_filesystem___cpp2rust_directory_ =
            (object as *mut ::libc::c_void).cast();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_11(
            __p,
            RvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_destroy_115(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_116(
    _a0: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut object: *mut std_filesystem_path,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_filesystem_path>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_117(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut object: *mut std_shared_ptr_std_filesystem___cpp2rust_directory_,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    <std_shared_ptr_std_filesystem___cpp2rust_directory_ as Destructible>::destroy(
        LvalueRef::bind(&raw mut (*object)),
    );
}
pub unsafe fn allocator_operator_EqualEqual_118(
    _a0: LvalueRef<Const<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>>,
) -> bool {
    let _a0 =
        _a0.as_ptr() as *const CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    let _a1 =
        _a1.as_ptr() as *const CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    return true;
}
pub unsafe fn basic_string_swap_68(
    self_: LvalueRef<Vec<libc::c_char>>,
    other: LvalueRef<Vec<libc::c_char>>,
) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *mut Vec<libc::c_char>;
    swap((self_).bind_lvalue(), (other).bind_lvalue());
}
pub unsafe fn basic_string_construct_66(
    __return: *mut Vec<libc::c_char>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<libc::c_char>;
    __return.write(
        std::slice::from_raw_parts(
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            )),
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            )),
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_operator_PlusEqual_67(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    return LvalueRef::bind({
        let mut __tmp_202 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_203 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts(__tmp_202, __tmp_203).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn char_traits_eq_34(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_eq_37(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.as_ptr() as *const u16;
    let b = b.as_ptr() as *const u16;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_eq_39(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.as_ptr() as *const u32;
    let b = b.as_ptr() as *const u32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_42(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
impl Swappable for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_filesystem_path__true_
{
    type IndirectionResult = LvalueRef<Const<std_filesystem_path>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const std_filesystem_path)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_filesystem_path__true_
{
    type IndirectionResult = LvalueRef<Const<std_filesystem_path>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const std_filesystem_path)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_filesystem_path_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_filesystem_path_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_filesystem_path__true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_filesystem_path__true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_shared_ptr_std_filesystem___cpp2rust_directory_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_9(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_filesystem_path::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Swappable for std_filesystem_path_iterator {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_filesystem_path_iterator {
    type IndirectionResult = LvalueRef<Const<std_filesystem_path>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const std_filesystem_path)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_filesystem_path_iterator {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_5(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_filesystem_path_iterator {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        Self::operator_post_inc_6(LvalueRef::bind(&raw mut (*a)), __return, 0);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_11(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path_iterator {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_filesystem_path_iterator
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_69(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_filesystem_path_iterator
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_ne_70(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path_iterator {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_filesystem_path_iterator::constructor_5(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Self>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write((*args).clone());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std_filesystem_filesystem_error___state_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std_filesystem___cpp2rust_directory_ {
    __empty: EmptyObject,
}
impl CopyAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_const_std_filesystem_filesystem_error___state_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_filesystem_filesystem_error___state_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_filesystem_filesystem_error___state_::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const num_0);
    std::cell::LazyCell::force(&*&raw const den_2);
    std::cell::LazyCell::force(&*&raw const num_4);
    std::cell::LazyCell::force(&*&raw const den_5);
    std::cell::LazyCell::force(&*&raw const is_steady_11);
    std::cell::LazyCell::force(&*&raw const is_steady_12);
    std::cell::LazyCell::force(&*&raw const npos_40);
    std::cell::LazyCell::force(&*&raw const npos_43);
    std::cell::LazyCell::force(&*&raw const npos_45);
    std::cell::LazyCell::force(&*&raw const preferred_separator_58);
}
