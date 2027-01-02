extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static num_0: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_2: Value<i64> = Rc::new(RefCell::new((1000000000 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__1000000000_ {}
thread_local!(
    pub static num_4: Value<i64> =
        Rc::new(RefCell::new((1000000000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_5: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1000000000__1_ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_0: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(  { duration_cast_6 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_1__1000000000__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
    pub fn min() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        return {
            temporary!(__tmp_1: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_1 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::min() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_1__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return field!(this , since_epoch_).read() ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return field!(this , since_epoch_).read() ;
} pub fn min ( ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { return { temporary!(__tmp_2: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __v: Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(  { std_chrono_duration_long__std_ratio_1__1000000000__::min ( ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_duration_values_long_ {}
impl std_chrono_duration_values_long_ {
    pub fn min() -> i64 {
        return -9223372036854775808 as i64;
    }
}
pub fn duration_cast_7(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_3: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_3 = Rc::new(RefCell::new(if (1000000000 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (1 as i64) as i64 })
                    } else {
                        if (1 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1000000000 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1 as i64) as i64 })
                            } / { (1000000000 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_6(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_4: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    (d).clone(),
                                ))
                            }) as i64
                        } * { (1000000000 as i64) as i64 })
                    } else {
                        if (1000000000 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_1__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1000000000 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
pub fn operator_add_8(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_6: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_5 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_6, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_6.as_pointer(), LvalueRef::bind((a ).clone() )) )) , )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_7 = Rc::new(RefCell::new(b.read()))
                                    )),
                                )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_9(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_9: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_8 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_9 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_10, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_10.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn __read_clock_10(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let time: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_11 = { time.as_pointer() };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw(id)) {
            Ok(__ts) => {
                (__tmp_11).with_mut(|__t| {
                    __t.tv_sec = __ts.tv_sec() as i64;
                    __t.tv_nsec = __ts.tv_nsec() as i64;
                });
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    return {
        temporary!(__tmp_12: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_12 = Rc::new(RefCell::new(
                        (({ (*time.borrow()).tv_sec } as i64) * 1000000000_i64) + {
                            (*time.borrow()).tv_nsec
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
thread_local!(
    pub static is_steady_11: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_system_clock {}
impl std_chrono_system_clock {
    pub fn now ( ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_13: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(  { __read_clock_10 ( libc::CLOCK_REALTIME , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t = t.const_cast();
        return {
            temporary!(__tmp_15: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_14: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_14 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_15 = Rc::new(RefCell::new({
                                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , )
                            }))
                        );
                        duration_cast_7(LvalueRef::bind(__tmp_15.as_pointer()))
                    }))
                )))
            }) as ::libc::time_t
        };
    }    pub fn from_time_t ( t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let t: Value<::libc::time_t> = Rc::new(RefCell::new(t));
        return {
            temporary!(__tmp_17: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_16: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_16, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_16.as_pointer(), LvalueRef::bind(temporary!(__tmp_17, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_17.as_pointer(), LvalueRef::bind((t .as_pointer() ).reinterpret_cast::<i64 >() )) ) )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
thread_local!(
    pub static is_steady_12: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_filesystem___file_clock {}
impl std_filesystem___file_clock {
    pub fn now ( ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_18: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_18 = Rc::new(RefCell::new({ std_chrono_system_clock::now() })));
                std_filesystem___file_clock::from_sys_2_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef ::bind ( __tmp_18.as_pointer() ) , )
            }
        };
    }    pub fn from_sys_2_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let t = t.const_cast();
        return {
            temporary!(__tmp_20: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_22: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_21: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(  { temporary!(__tmp_20 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); temporary!(__tmp_21, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_21.as_pointer(), LvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(6437664000_i64 ))) )) ); operator_sub_9 ( LvalueRef ::bind ( __tmp_20.as_pointer() ) , LvalueRef ::bind ( __tmp_21.as_pointer() ) , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_filesystem_path_ {}
impl std_hash_std_filesystem_path_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> usize {
        let this = this.const_cast();
        let p = p.const_cast();
        return { hash_value_13(LvalueRef::bind((p).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_filesystem_path_ {}
impl std_equal_to_std_filesystem_path_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_filesystem_path>>,
        b: LvalueRef<Const<std_filesystem_path>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_eq_14(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_filesystem_path_ {}
impl std_less_std_filesystem_path_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_filesystem_path>>,
        b: LvalueRef<Const<std_filesystem_path>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_lt_15(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, name_).cloned();
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0;
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: Ptr<i8> = field!(this, name_).cloned();
            'loop_: while ((c.read()) as i32) != 0 {
                'for_body: {
                    hash = (({ hash } ^ { ((c.read()) as u8) as usize }) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0;
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0;
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = field!(this, name_).cloned();
        let mut b: Ptr<i8> = field!(other, name_).cloned();
        'loop_: while (((a.read()) as i32) != 0) && ({ (a.read()) as i32 } == { (b.read()) as i32 })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return { ((a.read()) as u8) as i32 } - { ((b.read()) as u8) as i32 };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char16_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u16>,
}
impl std_reverse_iterator_const_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = Ptr<u16>;
    type Reference = LvalueRef<Const<u16>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char32_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u32>,
}
impl std_reverse_iterator_const_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = Ptr<u32>;
    type Reference = LvalueRef<Const<u32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char16_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u16>,
}
impl std_reverse_iterator_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = Ptr<u16>;
    type Reference = LvalueRef<u16>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char32_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u32>,
}
impl std_reverse_iterator_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = Ptr<u32>;
    type Reference = LvalueRef<u32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_filesystem_path__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_filesystem_path__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_filesystem_path__true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_filesystem_path__true__
{
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = Ptr<std_filesystem_path>;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: LvalueRef<Const<std_filesystem_path>>,
) -> Ptr<std___cpp2rust_tree_node_std_filesystem_path_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_filesystem_path_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_tree_node_std_filesystem_path_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: LvalueRef<Const<std_filesystem_path>>,
) -> Ptr<std___cpp2rust_hash_node_std_filesystem_path_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_filesystem_path_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_hash_node_std_filesystem_path_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_18(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: RvalueRef<std_filesystem_path>,
) -> Ptr<std___cpp2rust_tree_node_std_filesystem_path_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_filesystem_path_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_tree_node_std_filesystem_path_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_19(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: LvalueRef<std_filesystem_path>,
) -> Ptr<std___cpp2rust_hash_node_std_filesystem_path_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_filesystem_path_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_hash_node_std_filesystem_path_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_20(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: RvalueRef<std_filesystem_path>,
) -> Ptr<std___cpp2rust_hash_node_std_filesystem_path_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_filesystem_path_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_hash_node_std_filesystem_path_::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_21(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_filesystem_path_>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_22(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_filesystem_path_>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_23(
    __return: Ptr<CxxAllocator<std_filesystem_path>>,
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_24(
    a: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    b: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_25(
    a: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    b: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_26(
    allocator: LvalueRef<CxxAllocator<std_filesystem_path>>,
    other: LvalueRef<CxxAllocator<std_filesystem_path>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<CxxAllocator<std_filesystem_path>>,
    other: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_filesystem_path_ {}
impl std___cpp2rust_key_of_set_std_filesystem_path_ {
    pub fn key(
        value: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_filesystem_path_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<std_filesystem_path>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_filesystem_path_>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_filesystem_path>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_filesystem_path> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_21 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_filesystem_path_>::null() , __allocator_ : Ptr::<CxxAllocator<std_filesystem_path>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_filesystem_path_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<std_filesystem_path>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_filesystem_path_>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_filesystem_path>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_filesystem_path> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_22 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { __node_ : Ptr::<std___cpp2rust_hash_node_std_filesystem_path_>::null() , __allocator_ : Ptr::<CxxAllocator<std_filesystem_path>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_filesystem_path__true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { position : <std___cpp2rust_tree_iterator_std_filesystem_path__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_filesystem_path__true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { position : <std___cpp2rust_hash_iterator_std_filesystem_path__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        {
            std___cpp2rust_hash_link {
                next: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<std_filesystem_path>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<std_filesystem_path>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<std_filesystem_path>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_filesystem_path::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_hash_node_std_filesystem_path_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(32)]
    pub value: std_filesystem_path,
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_filesystem_path_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        std_filesystem_path::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
pub fn __cpp2rust_next_bucket_count_29(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_30.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_31.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize)
    {
        ({
            let __idx0 = (first) as usize;
            primes_31.with(|rc| rc.borrow()[__idx0])
        }) as usize
    } else {
        n | 1_usize
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(
                    std___cpp2rust_hash_node_std_filesystem_path_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_filesystem_path__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_filesystem_path__true_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = Ptr<std_filesystem_path>;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
pub fn operator_ne_32(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_filesystem_path__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_filesystem_path__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_filesystem_path__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_filesystem_path__true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_filesystem_path__true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_filesystem_path__true_ {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = Ptr<std_filesystem_path>;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_
{
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_hash_link>,
    #[offset(8)]
    #[byte_size(8)]
    buckets_: Ptr<Ptr<std___cpp2rust_hash_link>>,
    #[offset(16)]
    bucket_count_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    max_load_factor_: f32,
    #[offset(40)]
    next_resize_: usize,
    #[offset(48)]
    #[byte_size(1)]
    hash_: std_hash_std_filesystem_path_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_filesystem_path_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_filesystem_path>,
}
impl std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_filesystem_path> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_filesystem_path_ >>, equal: LvalueRef<Const<std_equal_to_std_filesystem_path_ >>, allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_all_80_const_class_std_filesystem_path_ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_23 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_>, Value<bool>) > , value: LvalueRef<Const<std_filesystem_path >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > =   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__find_91_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_const_class_std_filesystem_path_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__count_90_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > , ) { let this = this.const_cast();   { __cpp2rust_delete_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_23: Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_23 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_32 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_23.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_filesystem_path__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_filesystem_path__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_filesystem_path >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_hash_node_std_filesystem_path_, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_hash_node_std_filesystem_path_, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_29 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > =   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__find_91_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_hash_node_std_filesystem_path_, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > =   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_class_std_filesystem_path_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_hash_node_std_filesystem_path_, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_hash_node_std_filesystem_path_, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_const_class_std_filesystem_path_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_filesystem_path >>, ) -> Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_filesystem_path_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_filesystem_path >, ) -> Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_filesystem_path >, ) -> Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_80_const_class_std_filesystem_path_ptr ( this: LvalueRef<Self> , mut first : Ptr< std_filesystem_path > , mut last : Ptr< std_filesystem_path > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __count_90_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__find_91_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { count . prefix_inc () ;
link = field!(link , next).cloned() ;
} return count ;
} fn __find_91_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_filesystem_path_>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_hash_node_std_filesystem_path_, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_filesystem_path_>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_30: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_31: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    ])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i8>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char__std_char_traits_char__::__length((chars).clone())
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_24: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_24 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_34(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_24.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i32>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u16>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<u16>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<u16>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char16_t__std_char_traits_char16_t__::__length((chars).clone())
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<u16>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize));
    }
    fn __length(mut chars: Ptr<u16>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_25: Value<u16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_25 = Rc::new(RefCell::new(0_u16)));
                char_traits_eq_37(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_25.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u32>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<u32>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<u32>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char32_t__std_char_traits_char32_t__::__length((chars).clone())
        });
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    fn __length(mut chars: Ptr<u32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_26: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_26 = Rc::new(RefCell::new(0_u32)));
                char_traits_eq_39(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_26.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_2(
        this: Ptr<Self>,
        mut first: Ptr<u32>,
        mut last: Ptr<u32>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char32_t_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_14_3(
        this: Ptr<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let chars = chars.const_cast();
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (chars ).clone() ) , )
        };
    }
}
thread_local!(
    pub static npos_40: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_41 = usize;
pub const anon_41___local: anon_41 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i32,
    #[offset(28)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                n,
            )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                },
            )
        };
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn end_26(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_41___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_41___local as usize
        };
    }
    pub fn operator_index_49(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) ) ;
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i32> = {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        };
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_27: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_27 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_42(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_27.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<i32>, mut from: Ptr<i32>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_i32);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (n < (2_usize).wrapping_mul({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this.clone()),
            )
        })) && (n > (anon_41___local as usize))
        {
            ( 2_usize ) . wrapping_mul (   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i32> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   ( first .read() ) as i32   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
    pub fn append_61_const_char32_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<u32>,
        mut last: Ptr<u32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   ( first .read() ) as i32   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
    pub fn append_63_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let chars = chars.const_cast();
        let view: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(chars.read()));
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(view .as_pointer() ) , ) }   ,   { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(view .as_pointer() ) , ) }   , ) }   ).as_pointer() ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
thread_local!(
    pub static npos_43: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_44 = usize;
pub const anon_44___local: anon_44 = 7;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u16>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: u16,
    #[offset(26)]
    #[byte_size(1)]
    allocator_: CxxAllocator<u16>,
}
impl std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(Default::default());
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind((other ).clone()) , )
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        };
    }
    pub fn to_std_basic_string_view_char16_t__std_char_traits_char16_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char16_t__std_char_traits_char16_t__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_44___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_44___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<u16> = {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__grow ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: u16) {
        let this = this.as_pointer();
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60 ( LvalueRef::bind(this.clone()) , 1_usize , c , )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __copy(mut to: Ptr<u16>, mut from: Ptr<u16>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_u16);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<u16> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u16)
                    .collect::<Box<[u16]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<u16>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_44___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u16> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<u16> = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u16> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<u16> = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , n , )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
}
impl Destructible
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
thread_local!(
    pub static npos_45: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_46 = usize;
pub const anon_46___local: anon_46 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: u32,
    #[offset(28)]
    #[byte_size(1)]
    allocator_: CxxAllocator<u32>,
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<u32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u32);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u32);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        };
    }
    pub fn to_std_basic_string_view_char32_t__std_char_traits_char32_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char32_t__std_char_traits_char32_t__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_46___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_46___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<u32> = {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__grow ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: u32) {
        let this = this.as_pointer();
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60 ( LvalueRef::bind(this.clone()) , 1_usize , c , )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __copy(mut to: Ptr<u32>, mut from: Ptr<u32>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_u32);
        }
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<u32> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u32)
                    .collect::<Box<[u32]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<u32>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_46___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u32> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<u32> = {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u32> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<u32> = {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this.clone()) , n , )
        };
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn append_61_const_wchar_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   ( first .read() ) as u32   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
}
impl Destructible
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_runtime_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_runtime_error {
    fn delete_virtual(__p: Ptr<std_runtime_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_runtime_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std_error_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_error_category>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_error_category>),
    pub __destroy: fn(Ptr<std_error_category>),
    pub name: fn(LvalueRef<Const<std_error_category>>) -> Ptr<i8>,
    pub message: fn(LvalueRef<Const<std_error_category>>, Ptr<Vec<i8>>, i32),
    pub default_error_condition:
        fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9:
        fn(LvalueRef<Const<std_error_category>>, LvalueRef<Const<std_error_code>>, i32) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().name;
        __f(this)
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().message;
        __f(this, __a0, __a1)
    }
    pub fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = this
            .const_cast()
            .with(|__s| __s.__vptr)
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().equivalent_8;
        __f(this, __a0, __a1)
    }
    pub fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl std_error_category {
    fn delete_virtual(__p: Ptr<std_error_category>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return this == (other);
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return this != (other);
    }
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return this < (other);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_error_condition {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    category_: Ptr<std_error_category>,
}
impl std_error_condition {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_pointer();
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_error_condition::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ generic_category_47() }).const_cast()),
            )
        };
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value_).read();
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, category_).cloned());
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_error_category::message_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                __return.clone(),
                field!(this, value_).read(),
            )
        };
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, value_).read() != 0;
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        {
            std_error_condition {
                value_: 0,
                category_: (({ generic_category_47() }).const_cast()),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_error_code {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    category_: Ptr<std_error_category>,
}
impl std_error_code {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_pointer();
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_error_code::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ system_category_48() }).const_cast()),
            )
        };
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value_).read();
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, category_).cloned());
    }
    pub fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.const_cast();
        return {
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                field!(this, value_).read(),
            )
        };
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_error_category::message_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                __return.clone(),
                field!(this, value_).read(),
            )
        };
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, value_).read() != 0;
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        {
            std_error_code {
                value_: 0,
                category_: (({ system_category_48() }).const_cast()),
            }
        }
    }
}
pub fn make_error_code_49(mut e: std_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            e as i32,
            LvalueRef::bind(({ generic_category_47() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_eq_50(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_error_category::operator_eq(
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((a).clone())) }).const_cast(),
            ),
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((b).clone())) }).const_cast(),
            ),
        )
    }) && ({ { std_error_condition::value(LvalueRef::bind((a).clone())) } } == {
        { std_error_condition::value(LvalueRef::bind((b).clone())) }
    });
}
impl std_error_category {
    pub fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.const_cast();
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind((this).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_error_category {
    pub fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.const_cast();
        let condition = condition.const_cast();
        return {
            temporary!(__tmp_28: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_28 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_50(
                    LvalueRef::bind(__tmp_28.as_pointer()),
                    LvalueRef::bind((condition).clone()),
                )
            }
        };
    }
}
impl std_error_category {
    pub fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.const_cast();
        let code = code.const_cast();
        return ({
            std_error_category::operator_eq(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind(
                    ({ std_error_code::category(LvalueRef::bind((code).clone())) }).const_cast(),
                ),
            )
        }) && ({ { std_error_code::value(LvalueRef::bind((code).clone())) } } == {
            condition
        });
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_generic_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_generic_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_generic_category>(
                    offset_of_field!(std___cpp2rust_generic_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_generic_category>(
                        offset_of_field!(std___cpp2rust_generic_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_generic_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_generic_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_generic_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"generic");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (libcc2rs::c_strerror(code)).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_system_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_system_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                    offset_of_field!(std___cpp2rust_system_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                        offset_of_field!(std___cpp2rust_system_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                        offset_of_field!(std___cpp2rust_system_category, __base),
                    ),
                ),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_system_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std___cpp2rust_system_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_system_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"system");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (libcc2rs::c_strerror(code)).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.const_cast();
        let mut known: bool =
            (code >= 0) && (code <= libc::EHWPOISON) && (code != 41) && (code != 58);
        if known {
            return {
                let __v: Value<std_error_condition> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_error_condition::constructor_2(
                    __v.as_pointer(),
                    code,
                    LvalueRef::bind(({ generic_category_47() }).const_cast()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind(field_ptr!(this, __base)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub fn generic_category_47() -> LvalueRef<Const<std_error_category>> {
    let _ = category_51.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_51.with(|v| v.as_pointer()), __base));
}
pub fn system_category_48() -> LvalueRef<Const<std_error_category>> {
    let _ = category_52.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_52.with(|v| v.as_pointer()), __base));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_system_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
    #[offset(40)]
    #[byte_size(16)]
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
}
impl std_system_error {
    fn delete_virtual(__p: Ptr<std_system_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub fn constructor_1(this: Ptr<Self>, code: std_error_code) {
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_29, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_29.as_pointer(),
                    )
                })),
            )
        };
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, code: std_error_code, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_30 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_31, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_31.as_pointer(),
                                )
                            })
                            .upgrade()
                            .deref())
                            .chars(),
                        );
                        __s
                    }))
                )),
            )
        };
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut code: std_error_code, mut what: Ptr<i8>) {
        {
            temporary!(__tmp_32: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_32 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        std_system_error::constructor_1(this.clone(), {
            let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_code::constructor_2(
                __v.as_pointer(),
                value,
                LvalueRef::bind((category).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<i8>>>,
    ) {
        let category = category.const_cast();
        let what = what.const_cast();
        std_system_error::constructor_2(
            this.clone(),
            {
                let __v: Value<std_error_code> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_error_code::constructor_2(
                    __v.as_pointer(),
                    value,
                    LvalueRef::bind((category).clone()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((what).clone()),
        );
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: Ptr<i8>,
    ) {
        let category = category.const_cast();
        {
            temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                {
                    let __v: Value<std_error_code> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_error_code::constructor_2(
                        __v.as_pointer(),
                        value,
                        LvalueRef::bind((category).clone()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                LvalueRef::bind(temporary!(
                    __tmp_33 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_8(this: Ptr<Self>, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write(field!(_a0, code_).cloned());
    }
    pub fn constructor_9(this: Ptr<Self>, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
thread_local!(
    static category_51: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_51.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static category_52: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_52.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<std_filesystem_filesystem_error___state>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem_filesystem_error___state>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub fn constructor_9(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_const_std_filesystem_filesystem_error___state_>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_const_std_filesystem_filesystem_error___state_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_filesystem_filesystem_error___state> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
}
impl Destructible for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_const_std_filesystem_filesystem_error___state_>>,
    ) -> LvalueRef<std_shared_ptr_const_std_filesystem_filesystem_error___state_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_34: Value<std_shared_ptr_const_std_filesystem_filesystem_error___state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_const_std_filesystem_filesystem_error___state_::swap ( LvalueRef::bind(temporary!(__tmp_34, std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_9(__tmp_34.as_pointer(), LvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std_filesystem_filesystem_error___state>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(  { std_shared_ptr_std_filesystem_filesystem_error___state_::__new_block_39_struct_std_filesystem_filesystem_error___state ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std_filesystem_filesystem_error___state_::__share_this_43_struct_std_filesystem_filesystem_error___state ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_filesystem_filesystem_error___state_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem_filesystem_error___state>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    fn __new_block_39_struct_std_filesystem_filesystem_error___state(
        mut p: Ptr<std_filesystem_filesystem_error___state>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(96usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_filesystem_filesystem_error___state_  as ZeroInitialization>::zero_init()); std___pointer_block_std_filesystem_filesystem_error___state_::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std_filesystem_filesystem_error___state>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_std_filesystem_filesystem_error___state(
        this: LvalueRef<Self>,
        mut p: Ptr<std_filesystem_filesystem_error___state>,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std_filesystem_filesystem_error___state_::__share_42_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std_filesystem___cpp2rust_directory>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(  { std_shared_ptr_std_filesystem___cpp2rust_directory_::__new_block_39_class_std_filesystem___cpp2rust_directory ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_::__share_this_43_class_std_filesystem___cpp2rust_directory ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem___cpp2rust_directory>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<std_filesystem___cpp2rust_directory>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_35: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_35 = Rc::new(RefCell::new(
                            <std_shared_ptr_std_filesystem___cpp2rust_directory_>::default()
                        ))
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<std_filesystem___cpp2rust_directory> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_filesystem___cpp2rust_directory> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, pointer_).cloned()).is_null());
    }
    fn __new_block_39_class_std_filesystem___cpp2rust_directory(
        mut p: Ptr<std_filesystem___cpp2rust_directory>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(80usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_filesystem___cpp2rust_directory_  as ZeroInitialization>::zero_init()); std___pointer_block_std_filesystem___cpp2rust_directory_::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_class_std_filesystem___cpp2rust_directory_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std_filesystem___cpp2rust_directory>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_class_std_filesystem___cpp2rust_directory(
        this: LvalueRef<Self>,
        mut p: Ptr<std_filesystem___cpp2rust_directory>,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_::__share_42_class_std_filesystem___cpp2rust_directory_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_36: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_36,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_9(
                            __tmp_36.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_37: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_37,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_11(
                            __tmp_37.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn default() -> Self {
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_ {
                pointer_: Ptr::<std_filesystem___cpp2rust_directory>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct std___control_block {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___control_block_VTable>,
    #[offset(8)]
    pub uses: i64,
    #[offset(16)]
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___control_block>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___control_block>),
    pub __destroy: fn(Ptr<std___control_block>),
    pub dispose: fn(LvalueRef<std___control_block>),
    pub deleter: fn(LvalueRef<std___control_block>, LvalueRef<Const<std_type_info>>) -> AnyPtr,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().dispose;
        __f(this)
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().deleter;
        __f(this, __a0)
    }
}
impl std___control_block {
    fn delete_virtual(__p: Ptr<std___control_block>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(1_i64);
        field!(this, weak_uses).write(1_i64);
    }
    pub fn deleter(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_type_info>>) -> AnyPtr {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        return AnyPtr::default();
    }
    pub fn acquire(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            {
                let __p = field_ptr!(block, uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub fn acquire_used(mut block: Ptr<std___control_block>) -> bool {
        if (block).is_null() {
            return false;
        }
        let uses: Value<i64> = Rc::new(RefCell::new(::libcc2rs::atomic_load(field_ptr!(
            block, uses
        ))));
        'loop_: while (*uses.borrow()) != 0_i64 {
            if ::libcc2rs::atomic_compare_exchange(
                field_ptr!(block, uses),
                uses.as_pointer(),
                { (*uses.borrow()) + 1_i64 },
                |__a, __b| __a == __b,
            ) {
                return true;
            }
        }
        return false;
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            if {
                let __p = field_ptr!(block, uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_sub(__a)).1
            } == 0_i64
            {
                {
                    std___control_block::dispose_virtual(LvalueRef::bind((block).clone()))
                };
                {
                    std___control_block::release_weak((block).clone())
                };
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            {
                let __p = field_ptr!(block, weak_uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            if {
                let __p = field_ptr!(block, weak_uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_sub(__a)).1
            } == 0_i64
            {
                {
                    let __p = (block).clone();
                    if !__p.is_null() {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(field!(_a0, uses).read());
        field!(this, weak_uses).write(field!(_a0, weak_uses).read());
    }
}
impl Destructible for std___control_block {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std_filesystem_filesystem_error___state_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem_filesystem_error___state>,
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem_filesystem_error___state_>(
            c"St15__pointer_blockINSt10filesystem16filesystem_error7__stateEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem_filesystem_error___state_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem_filesystem_error___state_,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___pointer_block_std_filesystem_filesystem_error___state_,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem_filesystem_error___state_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem_filesystem_error___state_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem_filesystem_error___state_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem_filesystem_error___state_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_filesystem_filesystem_error___state_::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std_filesystem_filesystem_error___state_>(
                        offset_of_field!(
                            std___pointer_block_std_filesystem_filesystem_error___state_,
                            __base
                        ),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_filesystem_filesystem_error___state_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std_filesystem_filesystem_error___state>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem_filesystem_error___state_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std_filesystem___cpp2rust_directory_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem___cpp2rust_directory>,
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
            c"St15__pointer_blockINSt10filesystem20__cpp2rust_directoryEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem___cpp2rust_directory_,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                )
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem___cpp2rust_directory_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem___cpp2rust_directory_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_filesystem___cpp2rust_directory_::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                        offset_of_field!(
                            std___pointer_block_std_filesystem___cpp2rust_directory_,
                            __base
                        ),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_filesystem___cpp2rust_directory_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std_filesystem___cpp2rust_directory>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem___cpp2rust_directory_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {}
pub fn make_shared_53(
    __return: Ptr<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    args_0: RvalueRef<std_filesystem_path>,
    args_1: RvalueRef<std_filesystem_path>,
    args_2: RvalueRef<Vec<i8>>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let mut p: Ptr<std_filesystem_filesystem_error___state> = {
        let __p = Ptr::alloc(
            <std_filesystem_filesystem_error___state as ZeroInitialization>::zero_init(),
        );
        std_filesystem_filesystem_error___state::constructor_1(
            __p.clone(),
            LvalueRef::bind((args_0).clone()),
            LvalueRef::bind((args_1).clone()),
            LvalueRef::bind((args_2).clone()),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn make_shared_54(
    __return: Ptr<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: RvalueRef<std_filesystem_path>,
    args_2: RvalueRef<Vec<i8>>,
) {
    let args_0 = args_0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let mut p: Ptr<std_filesystem_filesystem_error___state> = {
        let __p = Ptr::alloc(
            <std_filesystem_filesystem_error___state as ZeroInitialization>::zero_init(),
        );
        std_filesystem_filesystem_error___state::constructor_1(
            __p.clone(),
            LvalueRef::bind((args_0).clone()),
            LvalueRef::bind((args_1).clone()),
            LvalueRef::bind((args_2).clone()),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn make_shared_55(
    __return: Ptr<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: LvalueRef<Const<std_filesystem_path>>,
    args_2: RvalueRef<Vec<i8>>,
) {
    let args_0 = args_0.const_cast();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    let mut p: Ptr<std_filesystem_filesystem_error___state> = {
        let __p = Ptr::alloc(
            <std_filesystem_filesystem_error___state as ZeroInitialization>::zero_init(),
        );
        std_filesystem_filesystem_error___state::constructor_1(
            __p.clone(),
            LvalueRef::bind((args_0).clone()),
            LvalueRef::bind((args_1).clone()),
            LvalueRef::bind((args_2).clone()),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn operator_eq_56(
    a: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    b: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        { std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind((a).clone())) }
    } == {
        { std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind((b).clone())) }
    };
}
pub fn operator_ne_57(
    a: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    b: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        { std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind((a).clone())) }
    } != {
        { std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind((b).clone())) }
    };
}
thread_local!(
    pub static preferred_separator_58: Value<i8> = Rc::new(RefCell::new('/' as i8));
);
pub type std_filesystem_path_format = u8;
pub const std_filesystem_path_format_native_format: std_filesystem_path_format = 0;
pub const std_filesystem_path_format_generic_format: std_filesystem_path_format = 1;
pub const std_filesystem_path_format_auto_format: std_filesystem_path_format = 2;
pub fn operator_div_59(
    __return: Ptr<std_filesystem_path>,
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    let result: Ptr<std_filesystem_path> = __return.clone();
    __return.write((*a.upgrade().deref()).clone());
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    std_filesystem_path::operator_div_assign(
        LvalueRef::bind((result).clone()),
        LvalueRef::bind((b).clone()),
    );
    _returned_result.release();
    return;
}
pub fn operator_eq_14(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) == 0;
}
pub fn operator_ne_60(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) != 0;
}
pub fn operator_lt_15(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) < 0;
}
pub fn operator_le_61(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) <= 0;
}
pub fn operator_gt_62(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) > 0;
}
pub fn operator_ge_63(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) >= 0;
}
pub fn operator_shl_64(
    os: LvalueRef<Stream>,
    p: LvalueRef<Const<std_filesystem_path>>,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let p = p.const_cast();
    return LvalueRef::bind({
        let mut __tmp_38 = {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    std_filesystem_path::__cpp2rust_quoted(
                        LvalueRef::bind((p).clone()),
                        __v.as_pointer(),
                    )
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        os.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_38)));
        (os).clone()
    });
}
pub fn operator_shr_65(
    is: LvalueRef<Stream>,
    p: LvalueRef<std_filesystem_path>,
) -> LvalueRef<Stream> {
    let is = is.as_pointer();
    let p = p.as_pointer();
    let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_text = DestroyGuard::new(&text);
    let mut c: i8 = '\0' as i8;
    if (*{
        is.with_mut(|__v: &mut Stream| __v.extract(&mut c));
        (is).clone()
    }
    .upgrade()
    .deref())
    .is_failed()
    {
        return LvalueRef::bind((is).clone());
    }
    if (c as i32) == (('\"' as i8) as i32) {
        'loop_: while (!(*{
            is.with_mut(|__v: &mut Stream| __v.get_char(&mut c));
            (is).clone()
        }
        .upgrade()
        .deref())
        .is_failed())
            && ((c as i32) != (('\"' as i8) as i32))
        {
            if ((c as i32) == (('\\' as i8) as i32))
                && ((*{
                    is.with_mut(|__v: &mut Stream| __v.get_char(&mut c));
                    (is).clone()
                }
                .upgrade()
                .deref())
                .is_failed())
            {
                break;
            }
            text.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(c);
                (*__b0).push(0)
            });
        }
    } else {
        {
            is.with_mut(|__v: &mut Stream| __v.unget());
        };
        {
            is.with_mut(|__v: &mut Stream| __v.extract_string(&mut (*text.borrow_mut())));
        };
    }
    {
        temporary!(__tmp_39: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_39,
                std_filesystem_path::constructor_5(
                    __tmp_39.as_pointer(),
                    LvalueRef::bind(text.as_pointer()),
                    std_filesystem_path_format_auto_format
                )
            );
            assign!(p = RvalueRef(__tmp_39))
        }
    };
    return LvalueRef::bind((is).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct std_filesystem_path {
    #[offset(0)]
    #[byte_size(32)]
    pathname_: Vec<i8>,
}
impl std_filesystem_path {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, pathname_).write(vec![0]);
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_filesystem_path>) {
        let other = other.as_pointer();
        field!(this, pathname_)
            .write(field!(other, pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(other, pathname_).with_mut(|__b0| {
            (*__b0).clear();
            (*__b0).push(0)
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        s: RvalueRef<Vec<i8>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_pointer();
        field!(this, pathname_).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        field!(this, pathname_).write((*s.upgrade().deref()).clone());
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        s: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_40: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_40 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_66(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(s.as_pointer()),
                    LvalueRef::bind(__tmp_40.as_pointer()),
                )
            }
        };
    }
    pub fn constructor_7(this: Ptr<Self>, mut s: Ptr<i8>, mut _a1: std_filesystem_path_format) {
        field!(this, pathname_).write({
            let mut __bytes = (s).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_8(this: Ptr<Self>, mut s: Ptr<i32>, mut _a1: std_filesystem_path_format) {
        {
            temporary!(__tmp_42: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_41: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_41, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_41.as_pointer(), (s ).clone() , LvalueRef::bind(temporary!(__tmp_42 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_filesystem_path::__cpp2rust_encode(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(__tmp_41.as_pointer()),
                )
            }
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        {
            std_filesystem_path::__cpp2rust_encode(
                field_ptr!(this, pathname_),
                LvalueRef::bind((s).clone()),
            )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        s: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_44: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_43: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_43, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_14_3(__tmp_43.as_pointer(), LvalueRef::bind(s .as_pointer() ), LvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_filesystem_path::__cpp2rust_encode(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(__tmp_43.as_pointer()),
                )
            }
        };
    }
    pub fn constructor_11(this: Ptr<Self>, mut s: Ptr<u16>, mut _a1: std_filesystem_path_format) {
        std_filesystem_path::constructor_13(
            this.clone(),
            {
                let __v: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_4(
                    __v.as_pointer(),
                    (s).clone(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        std_filesystem_path::constructor_13(
            this.clone(),
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind((s ).clone()) , )
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub fn constructor_13(
        this: Ptr<Self>,
        s: std_basic_string_view_char16_t__std_char_traits_char16_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
            Rc::new(RefCell::new(s));
        field!(this, pathname_).write(vec![0]);
        object!(wide, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        {
            let mut i: usize = 0_usize;
            'loop_: while i
                < ({
                    std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                        LvalueRef::bind(s.as_pointer()),
                    )
                })
            {
                'for_body: {
                    let mut c: u32 = (({
                        std_basic_string_view_char16_t__std_char_traits_char16_t__::operator_index(
                            LvalueRef::bind(s.as_pointer()),
                            i,
                        )
                    })
                    .const_cast()
                    .read()) as u32;
                    if (c >= 55296_u32)
                        && (c < 56320_u32)
                        && ((i).wrapping_add(1_usize)
                            < ({
                                std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                                    LvalueRef::bind(s.as_pointer()),
                                )
                            }))
                    {
                        c = ( ( 65536_u32 ) . wrapping_add (     ( ( c ) . wrapping_sub ( 55296_u32 ) ) << 10     ) ) . wrapping_add (   (   ( ((  { std_basic_string_view_char16_t__std_char_traits_char16_t__ :: operator_index ( LvalueRef::bind(s .as_pointer() ) ,  *i .prefix_inc()  , ) }   ).const_cast().read()) as i32 ) - 56320   ) as u32   ) ;
                    }
                    ({
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(wide .as_pointer() ) ,   c as i32   , )
                    });
                }
                i.prefix_inc();
            }
        }
        {
            temporary!(__tmp_45: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                field!(this, pathname_).write(
                    (temporary!(__tmp_45, {
                        std_filesystem_path::__cpp2rust_encode(
                            __tmp_45.as_pointer(),
                            LvalueRef::bind(wide.as_pointer()),
                        )
                    }))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                );
            }
        };
    }
    pub fn constructor_14(this: Ptr<Self>, mut s: Ptr<u32>, mut _a1: std_filesystem_path_format) {
        std_filesystem_path::constructor_16(
            this.clone(),
            {
                let __v: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_4(
                    __v.as_pointer(),
                    (s).clone(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub fn constructor_15(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        std_filesystem_path::constructor_16(
            this.clone(),
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind((s ).clone()) , )
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub fn constructor_16(
        this: Ptr<Self>,
        s: std_basic_string_view_char32_t__std_char_traits_char32_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
            Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_47: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_46: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_46, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(__tmp_46.as_pointer(),   { std_basic_string_view_char32_t__std_char_traits_char32_t__::begin ( LvalueRef::bind(s .as_pointer() ) , ) }   ,   { std_basic_string_view_char32_t__std_char_traits_char32_t__::end ( LvalueRef::bind(s .as_pointer() ) , ) }   , LvalueRef::bind(temporary!(__tmp_47 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_filesystem_path::__cpp2rust_encode(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(__tmp_46.as_pointer()),
                )
            }
        };
    }
    pub fn operator_assign_20(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.as_pointer();
        {
            field!(this, pathname_).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_21(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.const_cast();
        {
            field!(this, pathname_).write({ (*s.upgrade().deref()).clone() });
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_22(
        this: LvalueRef<Self>,
        mut s: Ptr<i8>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let __s = (s).to_c_bytes();
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_23(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.as_pointer();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_assign_20(
                    LvalueRef::bind((this).clone()),
                    RvalueRef::bind((s).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn assign_24(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.const_cast();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_assign_21(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((s).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn assign_25(this: LvalueRef<Self>, mut s: Ptr<i8>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({ std_filesystem_path::operator_assign_22(LvalueRef::bind((this).clone()), s) })
                .as_pointer(),
        );
    }
    pub fn operator_div_assign(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        if ({ std_filesystem_path::is_absolute(LvalueRef::bind((p).clone())) })
            || ({ std_filesystem_path::empty(LvalueRef::bind(this.clone())) })
        {
            return LvalueRef::bind((assign!(*this = p)).as_pointer());
        }
        if { std_filesystem_path::has_filename(LvalueRef::bind(this.clone())) } {
            field!(this, pathname_).with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('/' as i8);
                (*__b0).push(0)
            });
        }
        {
            let mut __tmp_48 = { field!(p, pathname_).cloned() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_48).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn append(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_div_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((p).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_add_assign_30(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        {
            let mut __tmp_49 = { field!(p, pathname_).cloned() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_49).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_31(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.const_cast();
        {
            let mut __tmp_50 = { (*s.upgrade().deref()).clone() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_50).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_32(
        this: LvalueRef<Self>,
        s: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(s));
        {
            basic_string_operator_PlusEqual_67(
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                LvalueRef::bind(s.as_pointer()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_33(
        this: LvalueRef<Self>,
        mut s: Ptr<i8>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let __s = (s).to_c_bytes();
            field!(this, pathname_).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_34(
        this: LvalueRef<Self>,
        mut c: i8,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let mut __tmp_51 = { c };
            field!(this, pathname_).with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_51);
                (*__b0).push(0)
            })
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn concat(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_add_assign_30(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((p).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, pathname_).with_mut(|__b0| {
            (*__b0).clear();
            (*__b0).push(0)
        });
    }
    pub fn make_preferred(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn remove_filename(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let mut __tmp_52 =
                { { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) } };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(__tmp_52, usize::MAX, &[]));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_filename(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let replacement = replacement.const_cast();
        {
            std_filesystem_path::remove_filename(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_div_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((replacement).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn replace_extension(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let replacement = replacement.const_cast();
        let mut position: usize =
            { std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) };
        if position != usize::MAX {
            {
                field!(this, pathname_)
                    .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(position, usize::MAX, &[]));
            };
        }
        if (!({ std_filesystem_path::empty(LvalueRef::bind((replacement).clone())) }))
            && (((vec_elem!(replacement, pathname_, 0_usize).read()) as i32)
                != (('.' as i8) as i32))
        {
            field!(this, pathname_).with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('.' as i8);
                (*__b0).push(0)
            });
        }
        {
            let mut __tmp_53 = { field!(replacement, pathname_).cloned() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_53).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_filesystem_path>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            basic_string_swap_68(
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                LvalueRef::bind(field_ref!(other, pathname_).as_pointer()),
            )
        };
    }
    pub fn native(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(this, pathname_).as_pointer());
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, pathname_).decay();
    }
    pub fn to_Veci8(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn generic_string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { temporary!(__tmp_54: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));field!( temporary!(__tmp_54,   { std_filesystem_path::generic ( LvalueRef::bind(this.clone()) , __tmp_54.as_pointer() , ) }   )  , pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) } ) ;
        return;
    }
    pub fn wstring(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    ) {
        let this = this.const_cast();
        {
            std_filesystem_path::__cpp2rust_decode(
                __return.clone(),
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
            )
        };
        return;
    }
    pub fn generic_wstring(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_55: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_path::wstring(
                    LvalueRef::bind(temporary!(__tmp_55, {
                        std_filesystem_path::generic(
                            LvalueRef::bind(this.clone()),
                            __tmp_55.as_pointer(),
                        )
                    })),
                    __return.clone(),
                )
            }
        };
        return;
    }
    pub fn u16string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = this.const_cast();
        let result: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        > = __return.clone();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1(__return.clone()) ;
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            temporary!(__tmp_56: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __range2: Ptr<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            > = temporary!(__tmp_56, {
                std_filesystem_path::wstring(LvalueRef::bind(this.clone()), __tmp_56.as_pointer())
            });
            let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind((__range2 ).clone()) , )
            }));
            let __end2: Value<Ptr<i32>> = Rc::new(RefCell::new({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind((__range2).clone()),
                )
            }));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let mut c: i32 = (*__begin2.borrow()).read();
                let mut code: u32 = c as u32;
                if code >= 65536_u32 {
                    code = { (code).wrapping_sub(65536_u32) };
                    {
                        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind((result ).clone()) ,   ( ( 55296_u32 ) . wrapping_add (     code >> 10     ) ) as u16   , )
                    };
                    code = (56320_u32).wrapping_add(code & 1023_u32);
                }
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind((result ).clone()) ,   code as u16   , )
                });
            }
        }
        _returned_result.release();
        return;
    }
    pub fn generic_u16string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_57: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_path::u16string(
                    LvalueRef::bind(temporary!(__tmp_57, {
                        std_filesystem_path::generic(
                            LvalueRef::bind(this.clone()),
                            __tmp_57.as_pointer(),
                        )
                    })),
                    __return.clone(),
                )
            }
        };
        return;
    }
    pub fn u32string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let this = this.const_cast();
        object!(
            wide,
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            |wide| ({ std_filesystem_path::wstring(LvalueRef::bind(this.clone()), wide.clone(),) })
        );
        {
            temporary!(__tmp_58: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_12_1(__return.clone(),   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(wide .as_pointer() ) , ) }   ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(wide .as_pointer() ) , ) }   , LvalueRef::bind(temporary!(__tmp_58 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
        return;
    }
    pub fn generic_u32string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_59: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_path::u32string(
                    LvalueRef::bind(temporary!(__tmp_59, {
                        std_filesystem_path::generic(
                            LvalueRef::bind(this.clone()),
                            __tmp_59.as_pointer(),
                        )
                    })),
                    __return.clone(),
                )
            }
        };
        return;
    }
    pub fn u8string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn generic_u8string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { temporary!(__tmp_60: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));field!( temporary!(__tmp_60,   { std_filesystem_path::generic ( LvalueRef::bind(this.clone()) , __tmp_60.as_pointer() , ) }   )  , pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) } ) ;
        return;
    }
    pub fn compare_59(this: LvalueRef<Const<Self>>, s: LvalueRef<Const<Vec<i8>>>) -> i32 {
        let this = this.const_cast();
        let s = s.const_cast();
        return {
            temporary!(__tmp_61: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_61,
                    std_filesystem_path::constructor_5(
                        __tmp_61.as_pointer(),
                        LvalueRef::bind((s).clone()),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_61.as_pointer()),
                )
            }
        };
    }
    pub fn compare_60(
        this: LvalueRef<Const<Self>>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        return {
            temporary!(__tmp_62: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_62,
                    std_filesystem_path::constructor_6(
                        __tmp_62.as_pointer(),
                        (s).clone(),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_62.as_pointer()),
                )
            }
        };
    }
    pub fn compare_61(this: LvalueRef<Const<Self>>, mut s: Ptr<i8>) -> i32 {
        let this = this.const_cast();
        return {
            temporary!(__tmp_63: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_63,
                    std_filesystem_path::constructor_7(
                        __tmp_63.as_pointer(),
                        (s).clone(),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_63.as_pointer()),
                )
            }
        };
    }
    pub fn root_name(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        std_filesystem_path::constructor_1(__return.clone());
        return;
    }
    pub fn root_directory(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        if { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) } {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"/"),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_1(__return.clone());
        };
        return;
    }
    pub fn root_path(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        {
            std_filesystem_path::root_directory(LvalueRef::bind(this.clone()), __return.clone())
        };
        return;
    }
    pub fn relative_path(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        {
            temporary!(__tmp_64: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_filesystem_path::constructor_4(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_64 = Rc::new(RefCell::new({
                        let mut __tmp_65 = {
                            {
                                std_filesystem_path::relative_position(LvalueRef::bind(
                                    this.clone(),
                                ))
                            }
                        };
                        let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(__tmp_65)
                            ..::std::cmp::min(
                                (__tmp_65).saturating_add(usize::MAX),
                                ((*this.upgrade().deref()).pathname_)
                                    .len()
                                    .saturating_sub(1),
                            )]
                            .to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }))
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub fn parent_path(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        if !({ std_filesystem_path::has_relative_path(LvalueRef::bind(this.clone())) }) {
            __return.write((*this.upgrade().deref()).clone());
            return;
        }
        let mut end: usize =
            { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) };
        'loop_: while (end > 0_usize)
            && (((vec_elem!(this, pathname_, (end).wrapping_sub(1_usize)).read()) as i32)
                == (('/' as i8) as i32))
        {
            end.prefix_dec();
        }
        {
            temporary!(__tmp_66: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if (end == 0_usize)
                && ({ std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) })
            {
                std_filesystem_path::constructor_7(
                    __return.clone(),
                    Ptr::<i8>::from_string_literal(b"/"),
                    std_filesystem_path_format_auto_format,
                );
            } else {
                std_filesystem_path::constructor_4(
                    __return.clone(),
                    RvalueRef::bind(temporary!(
                        __tmp_66 = Rc::new(RefCell::new({
                            let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(0_usize)
                                ..::std::cmp::min(
                                    (0_usize).saturating_add(end),
                                    ((*this.upgrade().deref()).pathname_)
                                        .len()
                                        .saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }))
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub fn filename(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        {
            temporary!(__tmp_67: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_filesystem_path::constructor_4(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_67 = Rc::new(RefCell::new({
                        let mut __tmp_68 = {
                            {
                                std_filesystem_path::filename_position(LvalueRef::bind(
                                    this.clone(),
                                ))
                            }
                        };
                        let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(__tmp_68)
                            ..::std::cmp::min(
                                (__tmp_68).saturating_add(usize::MAX),
                                ((*this.upgrade().deref()).pathname_)
                                    .len()
                                    .saturating_sub(1),
                            )]
                            .to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }))
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub fn stem(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        let mut start: usize =
            { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) };
        let mut end: usize =
            { std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) };
        {
            temporary!(__tmp_69: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_filesystem_path::constructor_4(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_69 = Rc::new(RefCell::new(if end == usize::MAX {
                        {
                            let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this.upgrade().deref()).pathname_)
                                        .len()
                                        .saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    } else {
                        {
                            let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(start)
                                ..::std::cmp::min(
                                    (start).saturating_add((end).wrapping_sub(start)),
                                    ((*this.upgrade().deref()).pathname_)
                                        .len()
                                        .saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    }))
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub fn extension(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        let mut start: usize =
            { std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) };
        {
            temporary!(__tmp_70: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if start == usize::MAX {
                std_filesystem_path::constructor_1(__return.clone());
            } else {
                std_filesystem_path::constructor_4(
                    __return.clone(),
                    RvalueRef::bind(temporary!(
                        __tmp_70 = Rc::new(RefCell::new({
                            let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this.upgrade().deref()).pathname_)
                                        .len()
                                        .saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }))
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((*this.upgrade().deref()).pathname_).len() <= 1;
    }
    pub fn has_root_name(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn has_root_directory(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (!(((*this.upgrade().deref()).pathname_).len() <= 1))
            && (((vec_elem!(this, pathname_, 0_usize).read()) as i32) == (('/' as i8) as i32));
    }
    pub fn has_root_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) };
    }
    pub fn has_relative_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_path::relative_position(LvalueRef::bind(this.clone())) })
            != (((*this.upgrade().deref()).pathname_).len() - 1);
    }
    pub fn has_parent_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            temporary!(__tmp_71: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                std_filesystem_path::empty(LvalueRef::bind(temporary!(__tmp_71, {
                    std_filesystem_path::parent_path(
                        LvalueRef::bind(this.clone()),
                        __tmp_71.as_pointer(),
                    )
                })))
            })
        };
    }
    pub fn has_filename(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) })
            != (((*this.upgrade().deref()).pathname_).len() - 1);
    }
    pub fn has_stem(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_filesystem_path::has_filename(LvalueRef::bind(this.clone())) };
    }
    pub fn has_extension(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) })
            != usize::MAX;
    }
    pub fn is_absolute(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) };
    }
    pub fn is_relative(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({ std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) });
    }
    pub fn lexically_proximate(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_filesystem_path>,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.const_cast();
        let base = base.const_cast();
        object!(result, std_filesystem_path, |result| ({
            std_filesystem_path::lexically_relative(
                LvalueRef::bind(this.clone()),
                result.clone(),
                LvalueRef::bind((base).clone()),
            )
        }));
        __return.write(
            if { std_filesystem_path::empty(LvalueRef::bind(result.as_pointer())) } {
                (*this.upgrade().deref()).clone()
            } else {
                (*result.borrow()).clone()
            },
        );
        return;
    }
    pub fn __cpp2rust_quoted(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(
            vec!['\"' as i8; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        ));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (((*this.upgrade().deref()).pathname_).len() - 1) {
                'for_body: {
                    if (((vec_elem!(this, pathname_, i).read()) as i32) == (('\"' as i8) as i32))
                        || (((vec_elem!(this, pathname_, i).read()) as i32)
                            == (('\\' as i8) as i32))
                    {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push('\\' as i8);
                            (*__b0).push(0)
                        });
                    }
                    {
                        let mut __tmp_72 = { vec_elem!(this, pathname_, i).read() };
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(__tmp_72);
                            (*__b0).push(0)
                        })
                    };
                }
                i.prefix_inc();
            }
        }
        result.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).push('\"' as i8);
            (*__b0).push(0)
        });
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    fn filename_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut separator: usize =
            ((*this.upgrade().deref()).pathname_).rfind_chars(&['/' as i8], usize::MAX);
        return if separator == usize::MAX {
            0_usize
        } else {
            (separator).wrapping_add(1_usize)
        };
    }
    fn extension_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut start: usize =
            { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) };
        let mut dot: usize =
            ((*this.upgrade().deref()).pathname_).rfind_chars(&['.' as i8], usize::MAX);
        if (dot == usize::MAX)
            || (dot <= start)
            || ((dot == (start).wrapping_add(1_usize))
                && (((vec_elem!(this, pathname_, start).read()) as i32) == (('.' as i8) as i32))
                && ((dot).wrapping_add(1_usize)
                    == (((*this.upgrade().deref()).pathname_).len() - 1)))
        {
            return usize::MAX;
        }
        return dot;
    }
    fn relative_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut position: usize = 0_usize;
        'loop_: while (position < (((*this.upgrade().deref()).pathname_).len() - 1))
            && (((vec_elem!(this, pathname_, position).read()) as i32) == (('/' as i8) as i32))
        {
            position.prefix_inc();
        }
        return position;
    }
    fn __cpp2rust_encode(
        __return: Ptr<Vec<i8>>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let s = s.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: usize = 0_usize;
            'loop_: while { i }
                < {
                    {
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind((s ).clone()) , )
                    }
                }
            {
                'for_body: {
                    let mut c : u32 =   ((  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_49 ( LvalueRef::bind((s ).clone()) , i , ) }   ).const_cast().read()) as u32   ;
                    if c < 128_u32 {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(c as i8);
                            (*__b0).push(0)
                        });
                        break 'for_body;
                    }
                    if c < 2048_u32 {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push((192_u32 | (c >> 6)) as i8);
                            (*__b0).push(0)
                        });
                    } else {
                        if c < 65536_u32 {
                            result.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push((224_u32 | (c >> 12)) as i8);
                                (*__b0).push(0)
                            });
                        } else {
                            result.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push((240_u32 | (c >> 18)) as i8);
                                (*__b0).push(0)
                            });
                            result.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push((128_u32 | ((c >> 12) & 63_u32)) as i8);
                                (*__b0).push(0)
                            });
                        }
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push((128_u32 | ((c >> 6) & 63_u32)) as i8);
                            (*__b0).push(0)
                        });
                    }
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push((128_u32 | (c & 63_u32)) as i8);
                        (*__b0).push(0)
                    });
                }
                i.prefix_inc();
            }
        }
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    fn generic(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let __begin2: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                RandomAccessIterator::Vec(field_ref!(this, pathname_).decay()),
            ));
            let __end2: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                RandomAccessIterator::Vec((field_ref!(this, pathname_).decay()).to_last()),
            ));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let mut c: i8 =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .const_cast()
                        .read();
                if ((c as i32) != (('/' as i8) as i32))
                    || ((*result.borrow()).len() <= 1)
                    || ((({
                        let __n = (*result.borrow()).len() - 2;
                        result.decay().offset((__n) as isize)
                    }
                    .read()) as i32)
                        != (('/' as i8) as i32))
                {
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(c);
                        (*__b0).push(0)
                    });
                }
            }
        }
        std_filesystem_path::constructor_5(
            __return.clone(),
            LvalueRef::bind(result.as_pointer()),
            std_filesystem_path_format_auto_format,
        );
        return;
    }
}
impl MoveAssignable for std_filesystem_path {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_filesystem_path>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                field!(this, pathname_)
                    .write(field!(other, pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            };
            field!(other, pathname_).with_mut(|__b0| {
                (*__b0).clear();
                (*__b0).push(0)
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_69(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, path_).cloned() } == { field!(b, path_).cloned() })
        && ({ field!(a, position_).read() } == { field!(b, position_).read() });
}
pub fn operator_ne_70(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_69(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std_filesystem_path_iterator {
    #[offset(0)]
    #[byte_size(8)]
    path_: Ptr<std_filesystem_path>,
    #[offset(8)]
    position_: usize,
    #[offset(16)]
    #[byte_size(32)]
    element_: std_filesystem_path,
}
impl std_filesystem_path_iterator {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, path_).write(Ptr::<std_filesystem_path>::null());
        field!(this, position_).write(0_usize);
        std_filesystem_path::constructor_1(field_ptr!(this, element_));
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<std_filesystem_path>, mut position: usize) {
        field!(this, path_).write((p).clone());
        field!(this, position_).write(position);
        std_filesystem_path::constructor_1(field_ptr!(this, element_));
        {
            std_filesystem_path_iterator::load(LvalueRef::bind(this.clone()))
        };
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, element_));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std_filesystem_path> {
        let this = this.const_cast();
        return field_ptr!(this, element_);
    }
    pub fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_pointer();
        let s: Ptr<Vec<i8>> =
            ({ std_filesystem_path::native(LvalueRef::bind(field!(this, path_).cloned())) })
                .const_cast();
        let mut size: usize = (*s.upgrade().deref()).len() - 1;
        if (field!(this, position_).read() < size)
            && (((index!(s, field!(this, position_).read()).read()) as i32) != (('/' as i8) as i32))
        {
            field!(this, position_).write({
                (*s.upgrade().deref()).find_chars(&['/' as i8], field!(this, position_).read())
            });
            if field!(this, position_).read() == usize::MAX {
                field!(this, position_).write((size).wrapping_add(1_usize));
            } else {
                {
                    std_filesystem_path_iterator::skip_separators(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((s).clone()),
                    )
                };
            }
        } else if field!(this, position_).read() < size {
            {
                std_filesystem_path_iterator::skip_separators(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((s).clone()),
                )
            };
            if field!(this, position_).read() == size {
                field!(this, position_).write((size).wrapping_add(1_usize));
            }
        } else {
            field!(this, position_).write((size).wrapping_add(1_usize));
        }
        ({ std_filesystem_path_iterator::load(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_6(
        this: LvalueRef<Self>,
        __return: Ptr<std_filesystem_path_iterator>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_filesystem_path_iterator> = __return.clone();
        __return.write((*this.upgrade().deref()).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind((this).clone()));
        _returned_old.release();
        return;
    }
    pub fn operator_dec_7(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_pointer();
        let s: Ptr<Vec<i8>> =
            ({ std_filesystem_path::native(LvalueRef::bind(field!(this, path_).cloned())) })
                .const_cast();
        let mut end: usize = field!(this, position_).read();
        if ({ end } > { (*s.upgrade().deref()).len() - 1 }) {
            end = (*s.upgrade().deref()).len() - 1;
            if (((index!(s, (end).wrapping_sub(1_usize)).read()) as i32) == (('/' as i8) as i32))
                && ({
                    std_filesystem_path::has_relative_path(LvalueRef::bind(
                        field!(this, path_).cloned(),
                    ))
                })
            {
                field!(this, position_).write(end);
                {
                    std_filesystem_path_iterator::load(LvalueRef::bind(this.clone()))
                };
                return LvalueRef::bind((this).clone());
            }
        }
        'loop_: while (end > 0_usize)
            && (((index!(s, (end).wrapping_sub(1_usize)).read()) as i32) == (('/' as i8) as i32))
        {
            end.prefix_dec();
        }
        'loop_: while (end > 0_usize)
            && (((index!(s, (end).wrapping_sub(1_usize)).read()) as i32) != (('/' as i8) as i32))
        {
            end.prefix_dec();
        }
        field!(this, position_).write(end);
        {
            std_filesystem_path_iterator::load(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_dec_8(
        this: LvalueRef<Self>,
        __return: Ptr<std_filesystem_path_iterator>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_filesystem_path_iterator> = __return.clone();
        __return.write((*this.upgrade().deref()).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind((this).clone()));
        _returned_old.release();
        return;
    }
    fn skip_separators(this: LvalueRef<Self>, s: LvalueRef<Const<Vec<i8>>>) {
        let this = this.as_pointer();
        let s = s.const_cast();
        'loop_: while ({ field!(this, position_).read() } < { (*s.upgrade().deref()).len() - 1 })
            && (((index!(s, field!(this, position_).read()).read()) as i32) == (('/' as i8) as i32))
        {
            field!(this, position_).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    fn load(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let s: Ptr<Vec<i8>> =
            ({ std_filesystem_path::native(LvalueRef::bind(field!(this, path_).cloned())) })
                .const_cast();
        if { field!(this, position_).read() } >= { (*s.upgrade().deref()).len() - 1 } {
            {
                std_filesystem_path::clear(LvalueRef::bind(field_ptr!(this, element_)))
            };
        } else if ((index!(s, field!(this, position_).read()).read()) as i32)
            == (('/' as i8) as i32)
        {
            std_filesystem_path::operator_assign_22(
                LvalueRef::bind(field_ptr!(this, element_)),
                Ptr::<i8>::from_string_literal(b"/"),
            );
        } else {
            let mut end: usize =
                (*s.upgrade().deref()).find_chars(&['/' as i8], field!(this, position_).read());
            if end == usize::MAX {
                end = (*s.upgrade().deref()).len() - 1;
            }
            {
                temporary!(__tmp_73: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_73 = Rc::new(RefCell::new({
                            let mut __tmp_74 = { field!(this, position_).read() };
                            let mut __tmp1 = (*s.upgrade().deref())[(__tmp_74)
                                ..::std::cmp::min(
                                    (__tmp_74).saturating_add(
                                        (end).wrapping_sub(field!(this, position_).read()),
                                    ),
                                    (*s.upgrade().deref()).len().saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }))
                    );
                    std_filesystem_path::operator_assign_20(
                        LvalueRef::bind(field_ptr!(this, element_)),
                        RvalueRef::bind(__tmp_73.as_pointer()),
                    )
                }
            };
        }
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_filesystem_path_iterator>) {
        let _a0 = _a0.as_pointer();
        field!(this, path_).write({ (*_a0.upgrade().deref()).path_.clone() });
        field!(this, position_).write({ (*_a0.upgrade().deref()).position_ });
        std_filesystem_path::constructor_3(
            field_ptr!(this, element_),
            RvalueRef::bind(field_ptr!(_a0, element_)),
        );
    }
}
impl IteratorTraits for std_filesystem_path_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = Ptr<std_filesystem_path>;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std_filesystem_path {
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path_iterator>) {
        let this = this.const_cast();
        std_filesystem_path_iterator::constructor_2(
            __return.clone(),
            (this).clone(),
            if { std_filesystem_path::empty(LvalueRef::bind(this.clone())) } {
                1
            } else {
                0
            } as usize,
        );
        return;
    }
}
impl std_filesystem_path {
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path_iterator>) {
        let this = this.const_cast();
        std_filesystem_path_iterator::constructor_2(__return.clone(), (this).clone(), {
            (((*this.upgrade().deref()).pathname_).len() - 1).wrapping_add(1_usize)
        });
        return;
    }
}
impl std_filesystem_path {
    pub fn compare_58(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> i32 {
        let this = this.const_cast();
        let p = p.const_cast();
        if { ({ std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) }) as i32 }
            != {
                ({ std_filesystem_path::has_root_directory(LvalueRef::bind((p).clone())) }) as i32
            }
        {
            return if { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) } {
                1
            } else {
                -1_i32
            };
        }
        object!(a, std_filesystem_path_iterator, |a| ({
            std_filesystem_path::begin(LvalueRef::bind(this.clone()), a.clone())
        }));
        object!(b, std_filesystem_path_iterator, |b| ({
            std_filesystem_path::begin(LvalueRef::bind((p).clone()), b.clone())
        }));
        object!(a_end, std_filesystem_path_iterator, |a_end| ({
            std_filesystem_path::end(LvalueRef::bind(this.clone()), a_end.clone())
        }));
        object!(b_end, std_filesystem_path_iterator, |b_end| ({
            std_filesystem_path::end(LvalueRef::bind((p).clone()), b_end.clone())
        }));
        'loop_: while ({
            operator_ne_70(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        }) && ({
            operator_ne_70(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        }) {
            let mut order: i32 = (*({
                std_filesystem_path::native(LvalueRef::bind({
                    std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(a.as_pointer()))
                }))
            })
            .const_cast()
            .upgrade()
            .deref())
            .compare_chars(
                (*({
                    std_filesystem_path::native(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })
                .const_cast()
                .upgrade()
                .deref())
                .chars(),
            ) as i32;
            if order != 0 {
                return order;
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(a.as_pointer()));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(b.as_pointer()));
        }
        return if {
            operator_ne_70(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        } {
            1
        } else {
            if {
                operator_ne_70(
                    LvalueRef::bind(b.as_pointer()),
                    LvalueRef::bind(b_end.as_pointer()),
                )
            } {
                -1_i32
            } else {
                0
            }
        };
    }
}
impl std_filesystem_path {
    pub fn lexically_normal(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        if { std_filesystem_path::empty(LvalueRef::bind(this.clone())) } {
            std_filesystem_path::constructor_1(__return.clone());
            return;
        }
        let mut absolute: bool =
            { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) };
        object!(mut names, CxxVector<Vec<i8>>, |names| CxxVector::construct(
            names,
            ()
        ));
        let mut is_directory: bool = false;
        {
            object!(it, std_filesystem_path_iterator, |it| ({
                std_filesystem_path::begin(LvalueRef::bind(this.clone()), it.clone())
            }));
            'loop_: while {
                temporary!(__tmp_75: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_75, {
                        std_filesystem_path::end(
                            LvalueRef::bind(this.clone()),
                            __tmp_75.as_pointer(),
                        )
                    });
                    operator_ne_70(
                        LvalueRef::bind(it.as_pointer()),
                        LvalueRef::bind(__tmp_75.as_pointer()),
                    )
                }
            } {
                'for_body: {
                    let name: Ptr<Vec<i8>> = ({
                        std_filesystem_path::native(LvalueRef::bind({
                            std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                                it.as_pointer(),
                            ))
                        }))
                    })
                    .const_cast();
                    if (Ptr::<i8>::from_string_literal(b"/")).with_c_str(|__s| {
                        (*name.upgrade().deref())
                            [..(*name.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }) {
                        break 'for_body;
                    }
                    if ((*name.upgrade().deref()).len() <= 1)
                        || ((Ptr::<i8>::from_string_literal(b".")).with_c_str(|__s| {
                            (*name.upgrade().deref())
                                [..(*name.upgrade().deref()).len().saturating_sub(1)]
                                == *__s
                        }))
                    {
                        is_directory = true;
                    } else if (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                        (*name.upgrade().deref())
                            [..(*name.upgrade().deref()).len().saturating_sub(1)]
                            != *__s
                    }) {
                        CxxVector::push_back(&mut names, ((name).clone()).bind_lvalue_const());
                        is_directory = false;
                    } else if (!((names).empty()))
                        && (match ((names).back(),) {
                            (__tmp_76,) => {
                                (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                                    (*__tmp_76.upgrade().deref())
                                        [..(*__tmp_76.upgrade().deref()).len().saturating_sub(1)]
                                        != *__s
                                })
                            }
                        })
                    {
                        CxxVector::pop_back(&mut names);
                        is_directory = true;
                    } else if !(absolute) {
                        CxxVector::push_back(&mut names, ((name).clone()).bind_lvalue_const());
                        is_directory = false;
                    }
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(it.as_pointer()));
            }
        }
        let result: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (if absolute {
                Ptr::<i8>::from_string_literal(b"/")
            } else {
                Ptr::<i8>::from_string_literal(b"")
            })
            .to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (names).size() {
                'for_body: {
                    if i > 0_usize {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push('/' as i8);
                            (*__b0).push(0)
                        });
                    }
                    {
                        let mut __tmp_77 = { (*(names).element(i).upgrade().deref()).clone() };
                        (*result.borrow_mut()).append_chars((__tmp_77).chars());
                    };
                }
                i.prefix_inc();
            }
        }
        if (is_directory)
            && (!((names).empty()))
            && (match ((names).back(),) {
                (__tmp_78,) => (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                    (*__tmp_78.upgrade().deref())
                        [..(*__tmp_78.upgrade().deref()).len().saturating_sub(1)]
                        != *__s
                }),
            })
        {
            result.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('/' as i8);
                (*__b0).push(0)
            });
        }
        if (*result.borrow()).len() <= 1 {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"."),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_5(
                __return.clone(),
                LvalueRef::bind(result.as_pointer()),
                std_filesystem_path_format_auto_format,
            );
        };
        return;
    }
}
impl std_filesystem_path {
    pub fn lexically_relative(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_filesystem_path>,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.const_cast();
        let base = base.const_cast();
        if { ({ std_filesystem_path::is_absolute(LvalueRef::bind(this.clone())) }) as i32 } != {
            ({ std_filesystem_path::is_absolute(LvalueRef::bind((base).clone())) }) as i32
        } {
            std_filesystem_path::constructor_1(__return.clone());
            return;
        }
        object!(a, std_filesystem_path_iterator, |a| ({
            std_filesystem_path::begin(LvalueRef::bind(this.clone()), a.clone())
        }));
        object!(b, std_filesystem_path_iterator, |b| ({
            std_filesystem_path::begin(LvalueRef::bind((base).clone()), b.clone())
        }));
        object!(a_end, std_filesystem_path_iterator, |a_end| ({
            std_filesystem_path::end(LvalueRef::bind(this.clone()), a_end.clone())
        }));
        object!(b_end, std_filesystem_path_iterator, |b_end| ({
            std_filesystem_path::end(LvalueRef::bind((base).clone()), b_end.clone())
        }));
        'loop_: while ({
            operator_ne_70(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        }) && ({
            operator_ne_70(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        }) && ({
            operator_eq_14(
                LvalueRef::bind(
                    ({
                        std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                            a.as_pointer(),
                        ))
                    })
                    .const_cast(),
                ),
                LvalueRef::bind(
                    ({
                        std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    })
                    .const_cast(),
                ),
            )
        }) {
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(a.as_pointer()));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(b.as_pointer()));
        }
        if ({
            operator_eq_69(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        }) && ({
            operator_eq_69(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        }) {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"."),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let mut depth: i32 = 0;
        'loop_: while {
            operator_ne_70(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        } {
            'for_body: {
                if match (({
                    std_filesystem_path::native(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })
                .const_cast(),)
                {
                    (__tmp_79,) => (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                        (*__tmp_79.upgrade().deref())
                            [..(*__tmp_79.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                } {
                    depth.prefix_dec();
                } else if (!({
                    std_filesystem_path::empty(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })) && (match (({
                    std_filesystem_path::native(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })
                .const_cast(),)
                {
                    (__tmp_80,) => (Ptr::<i8>::from_string_literal(b".")).with_c_str(|__s| {
                        (*__tmp_80.upgrade().deref())
                            [..(*__tmp_80.upgrade().deref()).len().saturating_sub(1)]
                            != *__s
                    }),
                }) {
                    depth.prefix_inc();
                }
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(b.as_pointer()));
        }
        if (depth == 0)
            && (({
                operator_eq_69(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(a_end.as_pointer()),
                )
            }) || ({
                std_filesystem_path::empty(LvalueRef::bind({
                    std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(a.as_pointer()))
                }))
            }))
        {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"."),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let result: Ptr<std_filesystem_path> = __return.clone();
        std_filesystem_path::constructor_1(__return.clone());
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        if depth >= 0 {
            'loop_: while depth > 0 {
                'for_body: {
                    {
                        temporary!(__tmp_81: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_81,
                                std_filesystem_path::constructor_7(
                                    __tmp_81.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b".."),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std_filesystem_path::operator_div_assign(
                                LvalueRef::bind((result).clone()),
                                LvalueRef::bind(__tmp_81.as_pointer()),
                            )
                        }
                    };
                }
                depth.prefix_dec();
            }
            'loop_: while {
                operator_ne_70(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(a_end.as_pointer()),
                )
            } {
                'for_body: {
                    std_filesystem_path::operator_div_assign(
                        LvalueRef::bind((result).clone()),
                        LvalueRef::bind(
                            ({
                                std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                    a.as_pointer(),
                                ))
                            })
                            .const_cast(),
                        ),
                    );
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(a.as_pointer()));
            }
        }
        _returned_result.release();
        return;
    }
}
pub fn swap_71(a: LvalueRef<std_filesystem_path>, b: LvalueRef<std_filesystem_path>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        std_filesystem_path::swap(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    };
}
pub fn hash_value_13(p: LvalueRef<Const<std_filesystem_path>>) -> usize {
    let p = p.const_cast();
    let mut seed: usize = 0_usize;
    {
        object!(it, std_filesystem_path_iterator, |it| ({
            std_filesystem_path::begin(LvalueRef::bind((p).clone()), it.clone())
        }));
        'loop_: while {
            temporary!(__tmp_82: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_82, {
                    std_filesystem_path::end(LvalueRef::bind((p).clone()), __tmp_82.as_pointer())
                });
                operator_ne_70(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_82.as_pointer()),
                )
            }
        } {
            'for_body: {
                seed ^= (((StringHash::hash(
                    &(*({
                        std_filesystem_path::native(LvalueRef::bind({
                            std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                                it.as_pointer(),
                            ))
                        }))
                    })
                    .const_cast()
                    .upgrade()
                    .deref()),
                ))
                .wrapping_add(2654435769_usize))
                .wrapping_add(seed << 6))
                .wrapping_add(seed >> 2);
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(it.as_pointer()));
        }
    }
    return seed;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(96)]
pub struct std_filesystem_filesystem_error___state {
    #[offset(0)]
    #[byte_size(32)]
    pub path1: std_filesystem_path,
    #[offset(32)]
    #[byte_size(32)]
    pub path2: std_filesystem_path,
    #[offset(64)]
    #[byte_size(32)]
    pub what: Vec<i8>,
}
impl std_filesystem_filesystem_error___state {
    pub fn constructor_1(
        this: Ptr<Self>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        p2: LvalueRef<Const<std_filesystem_path>>,
        text: LvalueRef<Const<Vec<i8>>>,
    ) {
        let p1 = p1.const_cast();
        let p2 = p2.const_cast();
        let text = text.const_cast();
        field!(this, path1).write((*p1.upgrade().deref()).clone());
        field!(this, path2).write((*p2.upgrade().deref()).clone());
        field!(this, what).write((*text.upgrade().deref()).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_filesystem_filesystem_error___state>) {
        let _a0 = _a0.as_pointer();
        std_filesystem_path::constructor_3(
            field_ptr!(this, path1),
            RvalueRef::bind(field_ptr!(_a0, path1)),
        );
        std_filesystem_path::constructor_3(
            field_ptr!(this, path2),
            RvalueRef::bind(field_ptr!(_a0, path2)),
        );
        field!(this, what).write(field!(_a0, what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(72)]
pub struct std_filesystem_filesystem_error {
    #[offset(0)]
    #[byte_size(56)]
    pub __base: std_system_error,
    #[offset(56)]
    #[byte_size(16)]
    state_: std_shared_ptr_const_std_filesystem_filesystem_error___state_,
}
impl std_filesystem_filesystem_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_filesystem_filesystem_error>(
            c"NSt10filesystem16filesystem_errorE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_filesystem_filesystem_error>(offset_of_field!(
                    std_filesystem_filesystem_error,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_filesystem_filesystem_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_filesystem_filesystem_error>(offset_of_field!(
                    std_filesystem_filesystem_error,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_filesystem_filesystem_error>(offset_of_field!(
                    std_filesystem_filesystem_error,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_filesystem_filesystem_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                    .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                    .derived_ptr::<std_filesystem_filesystem_error>(offset_of_field!(
                        std_filesystem_filesystem_error,
                        __base
                    )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_filesystem_filesystem_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| {
            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
        })))
    }
}
impl std_filesystem_filesystem_error {
    fn delete_virtual(__p: Ptr<std_filesystem_filesystem_error>) {
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_filesystem_filesystem_error {
    fn destroy_virtual(this: LvalueRef<std_filesystem_filesystem_error>) {
        let __p = this.as_pointer();
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_filesystem_filesystem_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>, mut ec: std_error_code) {
        let what = what.const_cast();
        std_system_error::constructor_2(
            field_ptr!(this, __base),
            (ec).clone(),
            LvalueRef::bind((what).clone()),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_84: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_85: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_86: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_83: Value<std_shared_ptr_std_filesystem_filesystem_error___state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                field_ptr!(this, state_),
                RvalueRef::bind(temporary!(__tmp_83, {
                    temporary!(
                        __tmp_84,
                        std_filesystem_path::constructor_1(__tmp_84.as_pointer())
                    );
                    temporary!(
                        __tmp_85,
                        std_filesystem_path::constructor_1(__tmp_85.as_pointer())
                    );
                    temporary!(
                        __tmp_86 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"filesystem error: "))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            };
                            __tmp2.pop();
                            ({
                                std_runtime_error::what(LvalueRef::bind(field_ptr!(
                                    field_ptr!(this, __base),
                                    __base
                                )))
                            })
                            .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                            __tmp2.push(0);
                            __tmp2
                        }))
                    );
                    make_shared_53(
                        __tmp_83.as_pointer(),
                        RvalueRef::bind(__tmp_84.as_pointer()),
                        RvalueRef::bind(__tmp_85.as_pointer()),
                        RvalueRef::bind(__tmp_86.as_pointer()),
                    )
                })),
            )
        };
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        what: LvalueRef<Const<Vec<i8>>>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        mut ec: std_error_code,
    ) {
        let what = what.const_cast();
        let p1 = p1.const_cast();
        std_system_error::constructor_2(
            field_ptr!(this, __base),
            (ec).clone(),
            LvalueRef::bind((what).clone()),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_88: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_89: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_87: Value<std_shared_ptr_std_filesystem_filesystem_error___state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                field_ptr!(this, state_),
                RvalueRef::bind(temporary!(__tmp_87, {
                    temporary!(
                        __tmp_88,
                        std_filesystem_path::constructor_1(__tmp_88.as_pointer())
                    );
                    temporary!(
                        __tmp_89 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __tmp2 = {
                                            let mut __bytes = (Ptr::<i8>::from_string_literal(
                                                b"filesystem error: ",
                                            ))
                                            .to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        };
                                        __tmp2.pop();
                                        ({
                                            std_runtime_error::what(LvalueRef::bind(field_ptr!(
                                                field_ptr!(this, __base),
                                                __base
                                            )))
                                        })
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    };
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(b" ["))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*({
                                        std_filesystem_path::native(LvalueRef::bind((p1).clone()))
                                    })
                                    .const_cast()
                                    .upgrade()
                                    .deref())
                                    .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            (Ptr::<i8>::from_string_literal(b"]"))
                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                            __tmp2.push(0);
                            __tmp2
                        }))
                    );
                    make_shared_54(
                        __tmp_87.as_pointer(),
                        LvalueRef::bind((p1).clone()),
                        RvalueRef::bind(__tmp_88.as_pointer()),
                        RvalueRef::bind(__tmp_89.as_pointer()),
                    )
                })),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        what: LvalueRef<Const<Vec<i8>>>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        p2: LvalueRef<Const<std_filesystem_path>>,
        mut ec: std_error_code,
    ) {
        let what = what.const_cast();
        let p1 = p1.const_cast();
        let p2 = p2.const_cast();
        std_system_error::constructor_2(
            field_ptr!(this, __base),
            (ec).clone(),
            LvalueRef::bind((what).clone()),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_91: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_90: Value<std_shared_ptr_std_filesystem_filesystem_error___state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                field_ptr!(this, state_),
                RvalueRef::bind(temporary!(__tmp_90, {
                    temporary!(
                        __tmp_91 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __s = {
                                            let mut __tmp2 = {
                                                let mut __tmp2 = {
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(
                                                            b"filesystem error: ",
                                                        ))
                                                        .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                };
                                                __tmp2.pop();
                                                ({
                                                    std_runtime_error::what(LvalueRef::bind(
                                                        field_ptr!(
                                                            field_ptr!(this, __base),
                                                            __base
                                                        ),
                                                    ))
                                                })
                                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                                __tmp2.push(0);
                                                __tmp2
                                            };
                                            __tmp2.pop();
                                            (Ptr::<i8>::from_string_literal(b" ["))
                                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __s.append_chars(
                                            (*({
                                                std_filesystem_path::native(LvalueRef::bind(
                                                    (p1).clone(),
                                                ))
                                            })
                                            .const_cast()
                                            .upgrade()
                                            .deref())
                                            .chars(),
                                        );
                                        __s
                                    };
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(b"] ["))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*({
                                        std_filesystem_path::native(LvalueRef::bind((p2).clone()))
                                    })
                                    .const_cast()
                                    .upgrade()
                                    .deref())
                                    .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            (Ptr::<i8>::from_string_literal(b"]"))
                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                            __tmp2.push(0);
                            __tmp2
                        }))
                    );
                    make_shared_55(
                        __tmp_90.as_pointer(),
                        LvalueRef::bind((p1).clone()),
                        LvalueRef::bind((p2).clone()),
                        RvalueRef::bind(__tmp_91.as_pointer()),
                    )
                })),
            )
        };
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_filesystem_filesystem_error>>) {
        let _a0 = _a0.const_cast();
        std_system_error::constructor_8(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_9(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(_a0, state_)),
        );
    }
    pub fn path1(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            {
                std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, state_)),
                )
            },
            path1
        ));
    }
    pub fn path2(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            {
                std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, state_)),
                )
            },
            path2
        ));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(
            {
                std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, state_)),
                )
            },
            what
        )
        .decay();
    }
}
impl std_filesystem_path {
    fn __cpp2rust_decode(
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) {
        let s = s.const_cast();
        let result: Ptr<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        > = __return.clone();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return.clone(),
        );
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        let mut i: usize = 0_usize;
        'loop_: while { i } < { (*s.upgrade().deref()).len() - 1 } {
            let mut first: u32 = ((index!(s, i).read()) as u8) as u32;
            let mut length: usize = if first < 128_u32 {
                1
            } else {
                if first < 194_u32 {
                    0
                } else {
                    if first < 224_u32 {
                        2
                    } else {
                        if first < 240_u32 {
                            3
                        } else {
                            if first < 245_u32 { 4 } else { 0 }
                        }
                    }
                }
            } as usize;
            let mut c: u32 = if length == 1_usize {
                first
            } else {
                first & (255_u32 >> ((length).wrapping_add(1_usize)))
            };
            let mut valid: bool = (length != 0_usize)
                && ({ (i).wrapping_add(length) } <= { (*s.upgrade().deref()).len() - 1 });
            {
                let mut j: usize = 1_usize;
                'loop_: while (valid) && (j < length) {
                    'for_body: {
                        let mut next: u32 = ((index!(s, (i).wrapping_add(j)).read()) as u8) as u32;
                        valid = (next & 192_u32) == 128_u32;
                        c = (c << 6) | (next & 63_u32);
                    }
                    j.prefix_inc();
                }
            }
            if (!(valid))
                || ((length == 3_usize)
                    && ((c < 2048_u32) || ((c >= 55296_u32) && (c < 57344_u32))))
                || ((length == 4_usize) && ((c < 65536_u32) || (c > 1114111_u32)))
            {
                {
                    temporary!(__tmp_92: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(
                                <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(
                                ),
                            );
                            std_filesystem_filesystem_error::constructor_1(
                                __p.clone(),
                                LvalueRef::bind(temporary!(
                                    __tmp_92 = Rc::new(RefCell::new({
                                        let mut __bytes = (Ptr::<i8>::from_string_literal(
                                            b"Cannot convert character sequence",
                                        ))
                                        .to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                )),
                                { make_error_code_49(std_errc_illegal_byte_sequence) },
                            );
                            __p
                        },
                        "filesystem_error",
                        [
                            ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }))
                            }),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                                }))
                            }),
                        ],
                    )
                };
            }
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind((result ).clone()) ,   c as i32   , )
            });
            i = { (i).wrapping_add(length) };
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
pub fn operator_bitand_72(
    mut a: std_filesystem_perms,
    mut b: std_filesystem_perms,
) -> std_filesystem_perms {
    return ((a as u32) & (b as u32)) as std_filesystem_perms;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_filesystem_file_status {
    #[offset(0)]
    #[byte_size(1)]
    type__: std_filesystem_file_type,
    #[offset(4)]
    #[byte_size(4)]
    perms_: std_filesystem_perms,
}
impl std_filesystem_file_status {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut type_: std_filesystem_file_type,
        mut p: std_filesystem_perms,
    ) {
        field!(this, type__).write(type_);
        field!(this, perms_).write(p);
    }
    pub fn type_3(this: LvalueRef<Const<Self>>) -> std_filesystem_file_type {
        let this = this.const_cast();
        return field!(this, type__).read();
    }
    pub fn permissions_4(this: LvalueRef<Const<Self>>) -> std_filesystem_perms {
        let this = this.const_cast();
        return field!(this, perms_).read();
    }
    pub fn type_5(this: LvalueRef<Self>, mut type_: std_filesystem_file_type) {
        let this = this.as_pointer();
        field!(this, type__).write(type_);
    }
    pub fn permissions_6(this: LvalueRef<Self>, mut p: std_filesystem_perms) {
        let this = this.as_pointer();
        field!(this, perms_).write(p);
    }
}
impl Default for std_filesystem_file_status {
    fn default() -> Self {
        {
            std_filesystem_file_status {
                type__: std_filesystem_file_type_none,
                perms_: std_filesystem_perms_unknown,
            }
        }
    }
}
pub fn status_known_73(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        != std_filesystem_file_type_none;
}
pub fn exists_74(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ status_known_73({ *s.borrow() }) })
        && (({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
            != std_filesystem_file_type_not_found);
}
pub fn is_directory_75(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        == std_filesystem_file_type_directory;
}
pub fn is_regular_file_76(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        == std_filesystem_file_type_regular;
}
pub fn is_symlink_77(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        == std_filesystem_file_type_symlink;
}
pub fn is_other_78(mut s: std_filesystem_file_status) -> bool {
    return ({ exists_74(s) })
        && (!({ is_regular_file_76(s) }))
        && (!({ is_directory_75(s) }))
        && (!({ is_symlink_77(s) }));
}
pub fn __cpp2rust_set_errno_79(ec: LvalueRef<std_error_code>) {
    let ec = ec.as_pointer();
    {
        std_error_code::assign(
            LvalueRef::bind((ec).clone()),
            libcc2rs::cpp2rust_errno().read(),
            LvalueRef::bind(({ generic_category_47() }).const_cast()),
        )
    };
}
pub fn __cpp2rust_set_80(ec: LvalueRef<std_error_code>, mut e: std_errc) {
    let ec = ec.as_pointer();
    {
        std_error_code::assign(
            LvalueRef::bind((ec).clone()),
            e as i32,
            LvalueRef::bind(({ generic_category_47() }).const_cast()),
        )
    };
}
pub fn __cpp2rust_is_not_found_81(ec: LvalueRef<Const<std_error_code>>) -> bool {
    let ec = ec.const_cast();
    return (({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::ENOENT)
        || (({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::ENOTDIR);
}
pub fn __cpp2rust_type_82(st: LvalueRef<Const<libcc2rs::Stat>>) -> std_filesystem_file_type {
    let st = st.const_cast();
    let mut mode: u32 = field!(st, st_mode).read();
    return if ((mode) & 61440_u32) == ((32768) as u32) {
        std_filesystem_file_type_regular
    } else {
        if ((mode) & 61440_u32) == ((16384) as u32) {
            std_filesystem_file_type_directory
        } else {
            if ((mode) & 61440_u32) == ((8192) as u32) {
                std_filesystem_file_type_character
            } else {
                if ((mode) & 61440_u32) == ((24576) as u32) {
                    std_filesystem_file_type_block
                } else {
                    if ((mode) & 61440_u32) == ((4096) as u32) {
                        std_filesystem_file_type_fifo
                    } else {
                        if ((mode) & 61440_u32) == ((40960) as u32) {
                            std_filesystem_file_type_symlink
                        } else {
                            if ((mode) & 61440_u32) == ((49152) as u32) {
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
pub fn __cpp2rust_status_83(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut follow: bool,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if (if follow {
        {
            let mut __tmp_93 = { { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) } };
            let mut __tmp_94 = { st.as_pointer() };
            match (__tmp_93).with_c_bytes(nix::sys::stat::stat) {
                Ok(__s) => {
                    (__tmp_94).with_mut(|__st| *__st = Stat::from_libc(&__s));
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        }
    } else {
        libcc2rs::c_lstat(
            { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) },
            st.as_pointer(),
        )
    }) != 0
    {
        {
            __cpp2rust_set_errno_79(LvalueRef::bind((ec).clone()))
        };
        return {
            let __v: Value<std_filesystem_file_status> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_filesystem_file_status::constructor_2(
                __v.as_pointer(),
                if { __cpp2rust_is_not_found_81(LvalueRef::bind((ec).clone())) } {
                    std_filesystem_file_type_not_found
                } else {
                    if ({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::EOVERFLOW
                    {
                        std_filesystem_file_type_unknown
                    } else {
                        std_filesystem_file_type_none
                    }
                },
                std_filesystem_perms_unknown,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    return {
        let __v: Value<std_filesystem_file_status> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_filesystem_file_status::constructor_2(
            __v.as_pointer(),
            { __cpp2rust_type_82(LvalueRef::bind(st.as_pointer())) },
            {
                operator_bitand_72(
                    ({ (*st.borrow()).st_mode }) as std_filesystem_perms,
                    std_filesystem_perms_mask,
                )
            },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn status_84(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    return {
        __cpp2rust_status_83(
            LvalueRef::bind((p).clone()),
            true,
            LvalueRef::bind((ec).clone()),
        )
    };
}
pub fn status_85(p: LvalueRef<Const<std_filesystem_path>>) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let result: Value<std_filesystem_file_status> = Rc::new(RefCell::new({
        status_84(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    }));
    if ({ std_filesystem_file_status::type_3(LvalueRef::bind(result.as_pointer())) })
        == std_filesystem_file_type_none
    {
        {
            temporary!(__tmp_95: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_95 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"status")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return *result.borrow();
}
pub fn symlink_status_86(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    return {
        __cpp2rust_status_83(
            LvalueRef::bind((p).clone()),
            false,
            LvalueRef::bind((ec).clone()),
        )
    };
}
pub fn symlink_status_87(p: LvalueRef<Const<std_filesystem_path>>) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let result: Value<std_filesystem_file_status> = Rc::new(RefCell::new({
        symlink_status_86(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    }));
    if ({ std_filesystem_file_status::type_3(LvalueRef::bind(result.as_pointer())) })
        == std_filesystem_file_type_none
    {
        {
            temporary!(__tmp_96: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_96 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"symlink_status"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return *result.borrow();
}
pub fn file_size_88(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if {
        let mut __tmp_97 = { { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) } };
        let mut __tmp_98 = { st.as_pointer() };
        match (__tmp_97).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_98).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0
    {
        {
            __cpp2rust_set_errno_79(LvalueRef::bind((ec).clone()))
        };
        return -1_i32 as u64;
    }
    let mut type_: std_filesystem_file_type =
        { __cpp2rust_type_82(LvalueRef::bind(st.as_pointer())) };
    if type_ != std_filesystem_file_type_regular {
        {
            __cpp2rust_set_80(
                LvalueRef::bind((ec).clone()),
                if type_ == std_filesystem_file_type_directory {
                    std_errc_is_a_directory
                } else {
                    std_errc_not_supported
                },
            )
        };
        return -1_i32 as u64;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    return { (*st.borrow()).st_size } as u64;
}
pub fn file_size_89(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: u64 = {
        file_size_88(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_99: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_99 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot get file size"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}
pub fn hard_link_count_90(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if {
        let mut __tmp_100 = { { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) } };
        let mut __tmp_101 = { st.as_pointer() };
        match (__tmp_100).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_101).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0
    {
        {
            __cpp2rust_set_errno_79(LvalueRef::bind((ec).clone()))
        };
        return -1_i32 as u64;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    return { (*st.borrow()).st_nlink } as u64;
}
pub fn hard_link_count_91(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: u64 = {
        hard_link_count_90(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_102: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_102 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot get link count"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}pub fn last_write_time_92 ( p: LvalueRef<Const<std_filesystem_path >>, ec: LvalueRef<std_error_code >, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if {
        let mut __tmp_103 = { { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) } };
        let mut __tmp_104 = { st.as_pointer() };
        match (__tmp_103).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_104).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0
    {
        {
            __cpp2rust_set_errno_79(LvalueRef::bind((ec).clone()))
        };
        return {
            std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::min ( )
        };
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    let since_epoch: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(
        RefCell::new({
            temporary!(__tmp_105: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_106: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_105,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                        __tmp_105.as_pointer(),
                        LvalueRef::bind(
                            (field_ptr!(field_ptr!(st.as_pointer(), st_mtim), tv_sec))
                                .reinterpret_cast::<i64>()
                        )
                    )
                );
                temporary!(
                    __tmp_106,
                    std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                        __tmp_106.as_pointer(),
                        LvalueRef::bind(field_ptr!(field_ptr!(st.as_pointer(), st_mtim), tv_nsec))
                    )
                );
                operator_add_8(
                    LvalueRef::bind(__tmp_105.as_pointer()),
                    LvalueRef::bind(__tmp_106.as_pointer()),
                )
            }
        }),
    );
    return {
        temporary!(__tmp_109: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_108: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_107: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_107 = Rc::new(RefCell::new(  { temporary!(__tmp_108, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_108.as_pointer(), LvalueRef::bind(temporary!(__tmp_109 = Rc::new(RefCell::new(6437664000_i64 ))) )) ); operator_sub_9 ( LvalueRef ::bind ( since_epoch .as_pointer() ) , LvalueRef ::bind ( __tmp_108.as_pointer() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}pub fn last_write_time_93 ( p: LvalueRef<Const<std_filesystem_path >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result : std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ =   { last_write_time_92 ( LvalueRef ::bind ( (p ).clone() ) , LvalueRef ::bind ( ec .as_pointer() ) , ) }   ;
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_110: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_110 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot get file time"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_filesystem_directory_entry {
    #[offset(0)]
    #[byte_size(32)]
    path_: std_filesystem_path,
    #[offset(32)]
    #[byte_size(1)]
    type__: std_filesystem_file_type,
}
impl std_filesystem_directory_entry {
    pub fn constructor_1(this: Ptr<Self>) {
        std_filesystem_path::constructor_1(field_ptr!(this, path_));
        field!(this, type__).write(std_filesystem_file_type_none);
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_filesystem_directory_entry>) {
        let other = other.as_pointer();
        std_filesystem_path::constructor_3(
            field_ptr!(this, path_),
            RvalueRef::bind(field_ptr!(other, path_)),
        );
        field!(this, type__).write({ (*other.upgrade().deref()).type__ });
    }
    pub fn constructor_4(this: Ptr<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let p = p.const_cast();
        field!(this, path_).write((*p.upgrade().deref()).clone());
        field!(this, type__).write(std_filesystem_file_type_none);
        {
            std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this.clone()))
        };
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.const_cast();
        let ec = ec.as_pointer();
        field!(this, path_).write((*p.upgrade().deref()).clone());
        field!(this, type__).write(std_filesystem_file_type_none);
        {
            std_filesystem_directory_entry::refresh_14(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        };
        if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
            {
                std_filesystem_path::clear(LvalueRef::bind(field_ptr!(this, path_)))
            };
        }
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut type_: std_filesystem_file_type,
    ) {
        let p = p.const_cast();
        field!(this, path_).write((*p.upgrade().deref()).clone());
        field!(this, type__).write(type_);
    }
    pub fn assign_9(this: LvalueRef<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let this = this.as_pointer();
        let p = p.const_cast();
        assign!(*field_ptr!(this, path_) = p);
        {
            std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this.clone()))
        };
    }
    pub fn assign_10(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_pointer();
        let p = p.const_cast();
        let ec = ec.as_pointer();
        assign!(*field_ptr!(this, path_) = p);
        {
            std_filesystem_directory_entry::refresh_14(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn replace_filename_11(this: LvalueRef<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let this = this.as_pointer();
        let p = p.const_cast();
        {
            std_filesystem_path::replace_filename(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((p).clone()),
            )
        };
        {
            std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this.clone()))
        };
    }
    pub fn replace_filename_12(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_pointer();
        let p = p.const_cast();
        let ec = ec.as_pointer();
        {
            std_filesystem_path::replace_filename(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((p).clone()),
            )
        };
        {
            std_filesystem_directory_entry::refresh_14(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn refresh_13(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_111: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                    __tmp_111 = Rc::new(RefCell::new({
                        symlink_status_87(LvalueRef::bind(field_ptr!(this, path_)))
                    }))
                )))
            };
            field!(this, type__).write(__rhs)
        };
    }
    pub fn refresh_14(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) {
        let this = this.as_pointer();
        let ec = ec.as_pointer();
        {
            temporary!(__tmp_112: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                    __tmp_112 = Rc::new(RefCell::new({
                        symlink_status_86(
                            LvalueRef::bind(field_ptr!(this, path_)),
                            LvalueRef::bind((ec).clone()),
                        )
                    }))
                )))
            };
            field!(this, type__).write(__rhs)
        };
    }
    pub fn path(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, path_));
    }
    pub fn to_pconststd_filesystem_path(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, path_));
    }
    pub fn exists_17(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            exists_74({
                std_filesystem_directory_entry::known_status_54(LvalueRef::bind(this.clone()))
            })
        };
    }
    pub fn exists_18(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            exists_74({
                std_filesystem_directory_entry::known_status_55(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((ec).clone()),
                )
            })
        };
    }
    pub fn is_block_file_19(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_block;
    }
    pub fn is_block_file_20(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_53(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_block;
    }
    pub fn is_character_file_21(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_character;
    }
    pub fn is_character_file_22(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_53(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_character;
    }
    pub fn is_directory_23(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_directory;
    }
    pub fn is_directory_24(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_53(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_directory;
    }
    pub fn is_fifo_25(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_fifo;
    }
    pub fn is_fifo_26(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_53(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_fifo;
    }
    pub fn is_other_27(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            is_other_78({
                std_filesystem_directory_entry::known_status_54(LvalueRef::bind(this.clone()))
            })
        };
    }
    pub fn is_other_28(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            is_other_78({
                std_filesystem_directory_entry::known_status_55(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((ec).clone()),
                )
            })
        };
    }
    pub fn is_regular_file_29(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_regular;
    }
    pub fn is_regular_file_30(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_53(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_regular;
    }
    pub fn is_socket_31(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_socket;
    }
    pub fn is_socket_32(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_53(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_socket;
    }
    pub fn is_symlink_33(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            temporary!(__tmp_113: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (if field!(this, type__).read() != std_filesystem_file_type_none {
                field!(this, type__).read()
            } else {
                {
                    std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                        __tmp_113 = Rc::new(RefCell::new({
                            std_filesystem_directory_entry::symlink_status_43(LvalueRef::bind(
                                this.clone(),
                            ))
                        }))
                    )))
                }
            }) == std_filesystem_file_type_symlink
        };
    }
    pub fn is_symlink_34(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
        return {
            temporary!(__tmp_114: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (if field!(this, type__).read() != std_filesystem_file_type_none {
                field!(this, type__).read()
            } else {
                {
                    std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                        __tmp_114 = Rc::new(RefCell::new({
                            std_filesystem_directory_entry::symlink_status_44(
                                LvalueRef::bind(this.clone()),
                                LvalueRef::bind((ec).clone()),
                            )
                        }))
                    )))
                }
            }) == std_filesystem_file_type_symlink
        };
    }
    pub fn file_size_35(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        return { file_size_89(LvalueRef::bind(field_ptr!(this, path_))) };
    }
    pub fn file_size_36(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> u64 {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            file_size_88(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn hard_link_count_37(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        return { hard_link_count_91(LvalueRef::bind(field_ptr!(this, path_))) };
    }
    pub fn hard_link_count_38(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> u64 {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            hard_link_count_90(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }    pub fn last_write_time_39 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let this = this.const_cast();
        return { last_write_time_93(LvalueRef::bind(field_ptr!(this, path_))) };
    }    pub fn last_write_time_40 ( this: LvalueRef<Const<Self>> , ec: LvalueRef<std_error_code >, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            last_write_time_92(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn status_41(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.const_cast();
        return { status_85(LvalueRef::bind(field_ptr!(this, path_))) };
    }
    pub fn status_42(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            status_84(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn symlink_status_43(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.const_cast();
        return { symlink_status_87(LvalueRef::bind(field_ptr!(this, path_))) };
    }
    pub fn symlink_status_44(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            symlink_status_86(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_eq_14(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_ne_60(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_lt_15(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    pub fn operator_le(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_le_61(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    pub fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_gt_62(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    pub fn operator_ge(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_ge_63(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    fn has_type(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(this, type__).read() != std_filesystem_file_type_none)
            && (field!(this, type__).read() != std_filesystem_file_type_symlink);
    }
    fn type_52(this: LvalueRef<Const<Self>>) -> std_filesystem_file_type {
        let this = this.const_cast();
        return {
            temporary!(__tmp_115: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if { std_filesystem_directory_entry::has_type(LvalueRef::bind(this.clone())) } {
                field!(this, type__).read()
            } else {
                {
                    std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                        __tmp_115 = Rc::new(RefCell::new({
                            std_filesystem_directory_entry::status_41(LvalueRef::bind(this.clone()))
                        }))
                    )))
                }
            }
        };
    }
    fn type_53(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_type {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        if { std_filesystem_directory_entry::has_type(LvalueRef::bind(this.clone())) } {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
            return field!(this, type__).read();
        }
        return {
            temporary!(__tmp_116: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                    __tmp_116 = Rc::new(RefCell::new({
                        std_filesystem_directory_entry::status_42(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind((ec).clone()),
                        )
                    }))
                )))
            }
        };
    }
    fn known_status_54(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.const_cast();
        return {
            let __v: Value<std_filesystem_file_status> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_filesystem_file_status::constructor_2(
                __v.as_pointer(),
                { std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) },
                std_filesystem_perms_unknown,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn known_status_55(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            let __v: Value<std_filesystem_file_status> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_filesystem_file_status::constructor_2(
                __v.as_pointer(),
                {
                    std_filesystem_directory_entry::type_53(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((ec).clone()),
                    )
                },
                std_filesystem_perms_unknown,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(80)]
pub struct std_filesystem___cpp2rust_directory {
    #[offset(0)]
    #[byte_size(40)]
    pub entry: std_filesystem_directory_entry,
    #[offset(40)]
    #[byte_size(32)]
    path_: std_filesystem_path,
    #[offset(72)]
    #[byte_size(8)]
    directory_: Ptr<libcc2rs::CDir>,
}
impl std_filesystem___cpp2rust_directory {
    pub fn constructor_1(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut skip_permission_denied: bool,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.const_cast();
        let ec = ec.as_pointer();
        std_filesystem_directory_entry::constructor_1(field_ptr!(this, entry));
        field!(this, path_).write((*p.upgrade().deref()).clone());
        field!(this, directory_).write(
            match ({ std_filesystem_path::c_str(LvalueRef::bind((p).clone())) }).with_c_bytes(
                |__path| {
                    nix::dir::Dir::open(
                        __path,
                        nix::fcntl::OFlag::O_RDONLY,
                        nix::sys::stat::Mode::empty(),
                    )
                },
            ) {
                Ok(__dir) => Ptr::alloc(CDir::from_dir(__dir)),
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    Ptr::null()
                }
            },
        );
        if !((field!(this, directory_).cloned()).is_null()) {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
            return;
        }
        ({ __cpp2rust_set_errno_79(LvalueRef::bind((ec).clone())) });
        if (skip_permission_denied)
            && (({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::EACCES)
        {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
        }
    }
    pub fn is_open(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, directory_).cloned()).is_null());
    }
    pub fn advance(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_pointer();
        let ec = ec.as_pointer();
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
        'loop_: while true {
            libcc2rs::cpp2rust_errno().write(0);
            let mut next: Ptr<libcc2rs::Dirent> = (field!(this, directory_).cloned()).with(|__d| {
                let __i = __d.pos.get();
                if __i >= __d.entries.len() {
                    Ptr::null()
                } else {
                    __d.pos.set(__i + 1);
                    let __e = &__d.entries[__i];
                    Ptr::alloc(Dirent::from_entry(__e.0, &__e.1, __e.2))
                }
            });
            if (next).is_null() {
                if (libcc2rs::cpp2rust_errno().read()) != 0 {
                    {
                        __cpp2rust_set_errno_79(LvalueRef::bind((ec).clone()))
                    };
                }
                return false;
            }
            let name: Value<Vec<i8>> = Rc::new(RefCell::new({
                let mut __bytes = (array_field_ptr!(next, d_name)).to_c_bytes();
                __bytes.push(0);
                __bytes
            }));
            let _dtor_name = DestroyGuard::new(&name);
            if ((Ptr::<i8>::from_string_literal(b".")).with_c_str(|__s| {
                (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] != *__s
            })) && ((Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] != *__s
            })) {
                {
                    temporary!(__tmp_119: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_118: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_117: Value<std_filesystem_directory_entry > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_117,
                            std_filesystem_directory_entry::constructor_6(
                                __tmp_117.as_pointer(),
                                LvalueRef::bind(temporary!(__tmp_118, {
                                    temporary!(
                                        __tmp_119,
                                        std_filesystem_path::constructor_5(
                                            __tmp_119.as_pointer(),
                                            LvalueRef::bind(name.as_pointer()),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    operator_div_59(
                                        __tmp_118.as_pointer(),
                                        LvalueRef::bind(field_ptr!(this, path_)),
                                        LvalueRef::bind(__tmp_119.as_pointer()),
                                    )
                                })),
                                {
                                    std_filesystem___cpp2rust_directory::type_(
                                        field!(next, d_type).read(),
                                    )
                                }
                            )
                        );
                        assign!(*field_ptr!(this, entry) = RvalueRef(__tmp_117))
                    }
                };
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn type_(mut t: u8) -> std_filesystem_file_type {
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
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(this, directory_).cloned()).is_null()) {
            {
                (field!(this, directory_).cloned()).delete();
                0
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, entry)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_filesystem_path_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<std_filesystem_path>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_tree_node_std_filesystem_path_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<std_filesystem_path>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        std_filesystem_path::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct std___cpp2rust_tree_node_std_filesystem_path_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(32)]
    pub value: std_filesystem_path,
}
impl std___cpp2rust_tree_node_std_filesystem_path_ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_filesystem_path_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        std_filesystem_path::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
pub fn __cpp2rust_tree_next_94(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((field!(link, right).cloned()).is_null()) {
        link = field!(link, right).cloned();
        'loop_: while !((field!(link, left).cloned()).is_null()) {
            link = field!(link, left).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, right).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return if { field!(link, right).cloned() } != { (parent).clone() } {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_95(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (field!(link, red).read())
        && (((field!(link, parent).cloned()).is_null())
            || ({ field!(field!(link, parent).cloned(), parent).cloned() } == { (link).clone() }))
    {
        return field!(link, right).cloned();
    }
    if !((field!(link, left).cloned()).is_null()) {
        link = field!(link, left).cloned();
        'loop_: while !((field!(link, right).cloned()).is_null()) {
            link = field!(link, right).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_96(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(from, parent).cloned();
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((to).clone());
    } else if { (from).clone() } == { field!(parent, left).cloned() } {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_97(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_96((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_98(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_96((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_99(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if { (parent).clone() } == { field!(header, left).cloned() } {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if { (parent).clone() } == { field!(header, right).cloned() } {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { field!(header, parent).cloned() })
        && (field!(field!(link, parent).cloned(), red).read())
    {
        parent = field!(link, parent).cloned();
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = field!(parent, parent).cloned();
        let mut parent_left: bool = { (parent).clone() } == { field!(grandparent, left).cloned() };
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            field!(grandparent, right).cloned()
        } else {
            field!(grandparent, left).cloned()
        };
        if (!((uncle).is_null())) && (field!(uncle, red).read()) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if { (link).clone() } == { field!(parent, right).cloned() } {
                {
                    __cpp2rust_tree_rotate_left_97((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_98((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_98((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_97((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_filesystem_path_>(offset_of_field!(
                    std___cpp2rust_tree_node_std_filesystem_path_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_filesystem_path__true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_94(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_filesystem_path__true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_94(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = Ptr<std_filesystem_path>;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
pub fn operator_ne_100(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_filesystem_path__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_filesystem_path__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_filesystem_path_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_filesystem_path>,
}
impl std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_filesystem_path> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_filesystem_path_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::insert_43_const_class_std_filesystem_path_ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_23 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_>, Value<bool>) > , value: LvalueRef<Const<std_filesystem_path >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_const_class_std_filesystem_path_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_filesystem_path__true_ , value: LvalueRef<Const<std_filesystem_path >>, ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_120: Value<(Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_120,   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_120.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_filesystem_path >>, ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__lower_bound_81_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > , ) { let this = this.const_cast();   { __cpp2rust_delete_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_121: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_121 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_100 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_121.as_pointer() ) , ) }   } { 'for_body: {   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_filesystem_path__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_std_filesystem_path__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_filesystem_path >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_tree_node_std_filesystem_path_, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_95 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_99 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_filesystem_path__true_ =   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_filesystem_path__true_ , mut node : Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); { return { temporary!(__tmp_122: Value<(Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_122,   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_122.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_tree_node_std_filesystem_path_, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_const_class_std_filesystem_path_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_tree_node_std_filesystem_path_, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_class_std_filesystem_path_ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< std_filesystem_path > , mut last : Ptr< std_filesystem_path > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { {   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::insert_40 ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} first . prefix_inc () ;
} } fn __new_77_const_class_std_filesystem_path_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_filesystem_path >>, ) -> Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_filesystem_path >, ) -> Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ , }
impl
    std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__
{
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<std_filesystem_path>>,
    ) {
        let __a0 = __a0.as_pointer();
        std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ , }
impl std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<std_filesystem_path> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_filesystem_path_ >>, __a3: LvalueRef<Const<std_equal_to_std_filesystem_path_ >>, __a4: LvalueRef<Const<CxxAllocator<std_filesystem_path> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
} }
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_124: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..32).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_123: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
            __tmp_123 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_124 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Ptr::<i8>::from_string_literal(b""),
                        Ptr::<i8>::from_string_literal(b"/"),
                        Ptr::<i8>::from_string_literal(b"a"),
                        Ptr::<i8>::from_string_literal(b"/a"),
                        Ptr::<i8>::from_string_literal(b"a/"),
                        Ptr::<i8>::from_string_literal(b"a/b"),
                        Ptr::<i8>::from_string_literal(b"/a/b/c.txt"),
                        Ptr::<i8>::from_string_literal(b"a//b"),
                        Ptr::<i8>::from_string_literal(b"//a//b//"),
                        Ptr::<i8>::from_string_literal(b".."),
                        Ptr::<i8>::from_string_literal(b"."),
                        Ptr::<i8>::from_string_literal(b"a/.."),
                        Ptr::<i8>::from_string_literal(b"a/../"),
                        Ptr::<i8>::from_string_literal(b"a/./b/../c"),
                        Ptr::<i8>::from_string_literal(b"../a"),
                        Ptr::<i8>::from_string_literal(b"../../a/b/.."),
                        Ptr::<i8>::from_string_literal(b"/.."),
                        Ptr::<i8>::from_string_literal(b"/../a"),
                        Ptr::<i8>::from_string_literal(b"./"),
                        Ptr::<i8>::from_string_literal(b"./a"),
                        Ptr::<i8>::from_string_literal(b"a/b/../.."),
                        Ptr::<i8>::from_string_literal(b"a/b/../../.."),
                        Ptr::<i8>::from_string_literal(b".bashrc"),
                        Ptr::<i8>::from_string_literal(b"a."),
                        Ptr::<i8>::from_string_literal(b"a.b.c"),
                        Ptr::<i8>::from_string_literal(b"..a"),
                        Ptr::<i8>::from_string_literal(b"dir.d/file"),
                        Ptr::<i8>::from_string_literal(b"dir/.hidden.txt"),
                        Ptr::<i8>::from_string_literal(b"a/b/."),
                        Ptr::<i8>::from_string_literal(b"/a/b/../"),
                        Ptr::<i8>::from_string_literal(b"a/../.."),
                        Ptr::<i8>::from_string_literal(b"../"),
                    ])))
                )
                .decay(),
                32
            )))
        );
        let __begin1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut s: Ptr<i8> = (*__begin1.borrow()).read();
            object!(
                p,
                std_filesystem_path::constructor_7(
                    (s).clone(),
                    std_filesystem_path_format_auto_format
                )
            );
            {
                temporary!(__tmp_140: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_141: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_142: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_143: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_144: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_145: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_146: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                match (match (match (match (match (match (match (match (match ((  { let _os: Ptr<Stream>  = match ((  { let _os: Ptr<Stream>  = match ((  { let _os: Ptr<Stream>  = match ((  { let _os: Ptr<Stream>  = match ((  { let _os: Ptr<Stream>  = match ((  { let _os: Ptr<Stream>  = match ((  { let _os: Ptr<Stream>  = { { {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   '[' as i8    ));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(s )));} } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b"] root=" ) )));libcc2rs::cout() } } ; temporary!(__tmp_140,   { std_filesystem_path::root_path ( LvalueRef::bind(p .as_pointer() ) , __tmp_140.as_pointer() , ) }   ); operator_shl_64 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_140.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_139,) => { {__tmp_139.with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" rel=" ) )));(__tmp_139 ).clone()} } } ; temporary!(__tmp_141,   { std_filesystem_path::relative_path ( LvalueRef::bind(p .as_pointer() ) , __tmp_141.as_pointer() , ) }   ); operator_shl_64 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_141.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_138,) => { {__tmp_138.with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" parent=" ) )));(__tmp_138 ).clone()} } } ; temporary!(__tmp_142,   { std_filesystem_path::parent_path ( LvalueRef::bind(p .as_pointer() ) , __tmp_142.as_pointer() , ) }   ); operator_shl_64 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_142.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_137,) => { {__tmp_137.with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" name=" ) )));(__tmp_137 ).clone()} } } ; temporary!(__tmp_143,   { std_filesystem_path::filename ( LvalueRef::bind(p .as_pointer() ) , __tmp_143.as_pointer() , ) }   ); operator_shl_64 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_143.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_136,) => { {__tmp_136.with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" stem=" ) )));(__tmp_136 ).clone()} } } ; temporary!(__tmp_144,   { std_filesystem_path::stem ( LvalueRef::bind(p .as_pointer() ) , __tmp_144.as_pointer() , ) }   ); operator_shl_64 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_144.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_135,) => { {__tmp_135.with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" ext=" ) )));(__tmp_135 ).clone()} } } ; temporary!(__tmp_145,   { std_filesystem_path::extension ( LvalueRef::bind(p .as_pointer() ) , __tmp_145.as_pointer() , ) }   ); operator_shl_64 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_145.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_134,) => { {__tmp_134.with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" norm=" ) )));(__tmp_134 ).clone()} } } ; temporary!(__tmp_146,   { std_filesystem_path::lexically_normal ( LvalueRef::bind(p .as_pointer() ) , __tmp_146.as_pointer() , ) }   ); operator_shl_64 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_146.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_133,) => { {__tmp_133.with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));(__tmp_133 ).clone()} } } , {   { std_filesystem_path::is_absolute ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_132, mut __tmp_147,) => { {__tmp_132.with_mut(|__v: &mut Stream| __v.put( __tmp_147  ));(__tmp_132 ).clone()} } } , {   { std_filesystem_path::has_root_directory ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_131, mut __tmp_148,) => { {__tmp_131.with_mut(|__v: &mut Stream| __v.put( __tmp_148  ));(__tmp_131 ).clone()} } } , {   { std_filesystem_path::has_relative_path ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_130, mut __tmp_149,) => { {__tmp_130.with_mut(|__v: &mut Stream| __v.put( __tmp_149  ));(__tmp_130 ).clone()} } } , {   { std_filesystem_path::has_parent_path ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_129, mut __tmp_150,) => { {__tmp_129.with_mut(|__v: &mut Stream| __v.put( __tmp_150  ));(__tmp_129 ).clone()} } } , {   { std_filesystem_path::has_filename ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_128, mut __tmp_151,) => { {__tmp_128.with_mut(|__v: &mut Stream| __v.put( __tmp_151  ));(__tmp_128 ).clone()} } } , {   { std_filesystem_path::has_stem ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_127, mut __tmp_152,) => { {__tmp_127.with_mut(|__v: &mut Stream| __v.put( __tmp_152  ));(__tmp_127 ).clone()} } } , {   { std_filesystem_path::has_extension ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_126, mut __tmp_153,) => { {__tmp_126.with_mut(|__v: &mut Stream| __v.put( __tmp_153  ));(__tmp_126 ).clone()} } } ,) { (__tmp_125,) => { {__tmp_125.with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" {" ) )));} } }
            };
            {
                object!(__begin2, std_filesystem_path_iterator, |__begin2| ({
                    std_filesystem_path::begin(LvalueRef::bind(p.as_pointer()), __begin2.clone())
                }));
                object!(__end2, std_filesystem_path_iterator, |__end2| ({
                    std_filesystem_path::end(LvalueRef::bind(p.as_pointer()), __end2.clone())
                }));
                'loop_: while {
                    operator_ne_70(
                        LvalueRef::bind(__begin2.as_pointer()),
                        LvalueRef::bind(__end2.as_pointer()),
                    )
                } {
                    'for_body: {
                        let e: Ptr<std_filesystem_path> = ({
                            std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                __begin2.as_pointer(),
                            ))
                        })
                        .const_cast();
                        {
                            {
                                let mut __tmp_154 = {
                                    {
                                        let __v: Value<Vec<i8>> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            std_filesystem_path::string(
                                                LvalueRef::bind((e).clone()),
                                                __v.as_pointer(),
                                            )
                                        };
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }
                                };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes(&__tmp_154))
                                });
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('|' as i8));
                            }
                        };
                    }
                    std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(
                        __begin2.as_pointer(),
                    ));
                }
            }
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"}")))
                });
            };
            object!(it, std_filesystem_path_iterator, |it| ({
                std_filesystem_path::end(LvalueRef::bind(p.as_pointer()), it.clone())
            }));
            'loop_: while {
                temporary!(__tmp_155: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_155, {
                        std_filesystem_path::begin(
                            LvalueRef::bind(p.as_pointer()),
                            __tmp_155.as_pointer(),
                        )
                    });
                    operator_ne_70(
                        LvalueRef::bind(it.as_pointer()),
                        LvalueRef::bind(__tmp_155.as_pointer()),
                    )
                }
            } {
                std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind(it.as_pointer()));
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes(
                                &(*({
                                    std_filesystem_path::native(LvalueRef::bind({
                                        std_filesystem_path_iterator::operator_arrow(
                                            LvalueRef::bind(it.as_pointer()),
                                        )
                                    }))
                                })
                                .const_cast()
                                .upgrade()
                                .deref()),
                            ))
                        });
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(';' as i8));
                    }
                };
            }
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            };
        }
    }
    let all: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b""),
        Ptr::<i8>::from_string_literal(b"/"),
        Ptr::<i8>::from_string_literal(b"a"),
        Ptr::<i8>::from_string_literal(b"a/"),
        Ptr::<i8>::from_string_literal(b"/b"),
        Ptr::<i8>::from_string_literal(b"b/c"),
        Ptr::<i8>::from_string_literal(b"../x"),
        Ptr::<i8>::from_string_literal(b"."),
    ])));
    {
        let __begin1: Value<Ptr<Ptr<i8>>> = Rc::new(RefCell::new(all.decay()));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new(all.decay().offset((8_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut a: Ptr<i8> = (*__begin1.borrow()).read();
            {
                let __begin2: Value<Ptr<Ptr<i8>>> = Rc::new(RefCell::new(all.decay()));
                let __end2: Value<Ptr<Ptr<i8>>> =
                    Rc::new(RefCell::new(all.decay().offset((8_i64) as isize)));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let mut b: Ptr<i8> = (*__begin2.borrow()).read();
                    object!(
                        x,
                        std_filesystem_path::constructor_7(
                            (a).clone(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    object!(
                        y,
                        std_filesystem_path::constructor_7(
                            (b).clone(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    {
                        temporary!(__tmp_160: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_164: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_165: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match (({
                            let _os: Ptr<Stream> = ({
                                let _os: Ptr<Stream> = match (
                                    match (
                                        match (
                                            ({
                                                temporary!(
                                                    __tmp_160,
                                                    operator_div_59(
                                                        __tmp_160.as_pointer(),
                                                        LvalueRef::bind(x.as_pointer()),
                                                        LvalueRef::bind(y.as_pointer()),
                                                    )
                                                );
                                                operator_shl_64(
                                                    LvalueRef::bind(libcc2rs::cout()),
                                                    LvalueRef::bind(__tmp_160.as_pointer()),
                                                )
                                            })
                                            .as_pointer(),
                                            {
                                                ({
                                                    std_filesystem_path::compare_58(
                                                        LvalueRef::bind(x.as_pointer()),
                                                        LvalueRef::bind(y.as_pointer()),
                                                    )
                                                }) < 0
                                            },
                                        ) {
                                            (__tmp_159, mut __tmp_161) => {
                                                __tmp_159.with_mut(|__v: &mut Stream| {
                                                    __v.put(__tmp_161)
                                                });
                                                (__tmp_159).clone()
                                            }
                                        },
                                        {
                                            {
                                                operator_eq_14(
                                                    LvalueRef::bind(x.as_pointer()),
                                                    LvalueRef::bind(y.as_pointer()),
                                                )
                                            }
                                        },
                                    ) {
                                        (__tmp_158, mut __tmp_162) => {
                                            __tmp_158
                                                .with_mut(|__v: &mut Stream| __v.put(__tmp_162));
                                            (__tmp_158).clone()
                                        }
                                    },
                                    {
                                        {
                                            operator_lt_15(
                                                LvalueRef::bind(x.as_pointer()),
                                                LvalueRef::bind(y.as_pointer()),
                                            )
                                        }
                                    },
                                ) {
                                    (__tmp_157, mut __tmp_163) => {
                                        __tmp_157.with_mut(|__v: &mut Stream| __v.put(__tmp_163));
                                        (__tmp_157).clone()
                                    }
                                };
                                temporary!(__tmp_164, {
                                    std_filesystem_path::lexically_relative(
                                        LvalueRef::bind(x.as_pointer()),
                                        __tmp_164.as_pointer(),
                                        LvalueRef::bind(y.as_pointer()),
                                    )
                                });
                                operator_shl_64(
                                    LvalueRef::bind(_os),
                                    LvalueRef::bind(__tmp_164.as_pointer()),
                                )
                            })
                            .as_pointer();
                            temporary!(__tmp_165, {
                                std_filesystem_path::lexically_proximate(
                                    LvalueRef::bind(x.as_pointer()),
                                    __tmp_165.as_pointer(),
                                    LvalueRef::bind(y.as_pointer()),
                                )
                            });
                            operator_shl_64(
                                LvalueRef::bind(_os),
                                LvalueRef::bind(__tmp_165.as_pointer()),
                            )
                        })
                        .as_pointer(),)
                        {
                            (__tmp_156,) => {
                                __tmp_156.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            }
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    };
                }
            }
        }
    }
    object!(
        p,
        std_filesystem_path::constructor_7(
            Ptr::<i8>::from_string_literal(b"/usr/lib/foo.tar.gz"),
            std_filesystem_path_format_auto_format
        )
    );
    {
        temporary!(__tmp_167: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_168: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_169: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_170: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_171: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match ((  { operator_shl_64 ( LvalueRef ::bind ( (  { operator_shl_64 ( LvalueRef ::bind ( (  { operator_shl_64 ( LvalueRef ::bind ( (  { operator_shl_64 ( LvalueRef ::bind ( (  { operator_shl_64 ( LvalueRef ::bind ( (  { operator_shl_64 ( LvalueRef ::bind ( libcc2rs::cout() ) , LvalueRef ::bind ( (  { let __object = p .as_pointer() ; temporary!(__tmp_167, std_filesystem_path::constructor_7(__tmp_167.as_pointer(), Ptr::<i8 >::from_string_literal(b".xz" ) , std_filesystem_path_format_auto_format ) ); std_filesystem_path::replace_extension ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_167.as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { let __object = p .as_pointer() ; temporary!(__tmp_168, std_filesystem_path::constructor_7(__tmp_168.as_pointer(), Ptr::<i8 >::from_string_literal(b"zip" ) , std_filesystem_path_format_auto_format ) ); std_filesystem_path::replace_extension ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_168.as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { temporary!(__tmp_169, std_filesystem_path::constructor_1(__tmp_169.as_pointer()) ); std_filesystem_path::replace_extension ( LvalueRef::bind(p .as_pointer() ) , LvalueRef ::bind ( __tmp_169.as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { let __object = p .as_pointer() ; temporary!(__tmp_170, std_filesystem_path::constructor_7(__tmp_170.as_pointer(), Ptr::<i8 >::from_string_literal(b"bar" ) , std_filesystem_path_format_auto_format ) ); std_filesystem_path::replace_filename ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_170.as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_path::remove_filename ( LvalueRef::bind(p .as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { let __object = p .as_pointer() ; temporary!(__tmp_171, std_filesystem_path::constructor_7(__tmp_171.as_pointer(), Ptr::<i8 >::from_string_literal(b"z" ) , std_filesystem_path_format_auto_format ) ); std_filesystem_path::replace_filename ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_171.as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_166,) => { {__tmp_166.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } }
    };
    {
        temporary!(__tmp_172: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_173: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_filesystem_path::operator_add_assign_34(
            LvalueRef::bind(
                ({
                    let __object = ({
                        let __object = p.as_pointer();
                        temporary!(
                            __tmp_172,
                            std_filesystem_path::constructor_7(
                                __tmp_172.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"x"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        std_filesystem_path::append(
                            LvalueRef::bind(__object),
                            LvalueRef::bind(__tmp_172.as_pointer()),
                        )
                    })
                    .as_pointer();
                    temporary!(
                        __tmp_173,
                        std_filesystem_path::constructor_7(
                            __tmp_173.as_pointer(),
                            Ptr::<i8>::from_string_literal(b".c"),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    std_filesystem_path::concat(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(__tmp_173.as_pointer()),
                    )
                })
                .as_pointer(),
            ),
            'c' as i8,
        )
    };
    {
        temporary!(__tmp_175: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_174: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_174,
                std_filesystem_path::constructor_4(
                    __tmp_174.as_pointer(),
                    RvalueRef::bind(temporary!(
                        __tmp_175 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                    std_filesystem_path_format_auto_format
                )
            );
            std_filesystem_path::operator_div_assign(
                LvalueRef::bind(p.as_pointer()),
                LvalueRef::bind(__tmp_174.as_pointer()),
            )
        }
    };
    std_filesystem_path::operator_add_assign_32(LvalueRef::bind(p.as_pointer()), {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            __v.as_pointer(),
            Ptr::<i8>::from_string_literal(b"zz"),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    {
        temporary!(__tmp_179: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            match (
                ({
                    operator_shl_64(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind(p.as_pointer()),
                    )
                })
                .as_pointer(),
                {
                    ((*temporary!(__tmp_179, {
                        std_filesystem_path::string(
                            LvalueRef::bind(p.as_pointer()),
                            __tmp_179.as_pointer(),
                        )
                    })
                    .upgrade()
                    .deref())
                    .len()
                        - 1) as u64
                },
            ) {
                (__tmp_177, mut __tmp_178) => {
                    __tmp_177.with_mut(|__v: &mut Stream| __v.put(__tmp_178));
                    (__tmp_177).clone()
                }
            },
        ) {
            (__tmp_176,) => {
                __tmp_176.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_181: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_182: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (({
            let _os: Ptr<Stream> = ({
                temporary!(
                    __tmp_181,
                    std_filesystem_path::constructor_7(
                        __tmp_181.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"a\"b\\c"),
                        std_filesystem_path_format_auto_format
                    )
                );
                operator_shl_64(
                    LvalueRef::bind(libcc2rs::cout()),
                    LvalueRef::bind(__tmp_181.as_pointer()),
                )
            })
            .as_pointer();
            temporary!(
                __tmp_182,
                std_filesystem_path::constructor_7(
                    __tmp_182.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"sp ace"),
                    std_filesystem_path_format_auto_format
                )
            );
            operator_shl_64(
                LvalueRef::bind(_os),
                LvalueRef::bind(__tmp_182.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_180,) => {
                __tmp_180.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(set,  std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__  , |set| { temporary!(__tmp_184: Value<Box<[ std_filesystem_path ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_183: Value<CxxInitializerList<std_filesystem_path> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__::constructor_11(set.clone(), ParameterObject::bind(temporary!(__tmp_183 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_184, { std_filesystem_path::constructor_7(__tmp_184.as_pointer().decay().offset(0), Ptr::<i8 >::from_string_literal(b"b" ) , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(__tmp_184.as_pointer().decay().offset(1), Ptr::<i8 >::from_string_literal(b"a/b" ) , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(__tmp_184.as_pointer().decay().offset(2), Ptr::<i8 >::from_string_literal(b"a" ) , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(__tmp_184.as_pointer().decay().offset(3), Ptr::<i8 >::from_string_literal(b"/a" ) , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(__tmp_184.as_pointer().decay().offset(4), Ptr::<i8 >::from_string_literal(b"a/b/" ) , std_filesystem_path_format_auto_format ) ;
} ).decay()  , 5) )))) )  });
    {
        let __begin1: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_> = Rc::new(
            RefCell::new({
                std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::begin_18 ( LvalueRef::bind(field_ptr!(set .as_pointer() , __base) ) , )
            }),
        );
        let __end1: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_> = Rc::new(
            RefCell::new({
                std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(field_ptr!(set .as_pointer() , __base) ) , )
            }),
        );
        'loop_: while {
            operator_ne_100(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let q: Ptr<std_filesystem_path> = ({
                    std___cpp2rust_tree_iterator_std_filesystem_path__true_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .const_cast();
                match (({
                    operator_shl_64(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind((q).clone()),
                    )
                })
                .as_pointer(),)
                {
                    (__tmp_185,) => {
                        __tmp_185.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_filesystem_path__true_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    object!(us,  std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__  , |us| { temporary!(__tmp_187: Value<Box<[ std_filesystem_path ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_186: Value<CxxInitializerList<std_filesystem_path> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_188: Value<std_hash_std_filesystem_path_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_189: Value<std_equal_to_std_filesystem_path_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_190: Value<CxxAllocator<std_filesystem_path> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__::constructor_13(us.clone(), ParameterObject::bind(temporary!(__tmp_186 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_187, { std_filesystem_path::constructor_7(__tmp_187.as_pointer().decay().offset(0), Ptr::<i8 >::from_string_literal(b"x" ) , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(__tmp_187.as_pointer().decay().offset(1), Ptr::<i8 >::from_string_literal(b"y" ) , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(__tmp_187.as_pointer().decay().offset(2), Ptr::<i8 >::from_string_literal(b"x" ) , std_filesystem_path_format_auto_format ) ;
} ).decay()  , 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_188 = Rc::new(RefCell::new(<std_hash_std_filesystem_path_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_189 = Rc::new(RefCell::new(<std_equal_to_std_filesystem_path_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_190 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        temporary!(__tmp_195: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_197: Value<std_hash_std_filesystem_path_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_198: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_199: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_193 = {
                            ({
                                std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::size ( LvalueRef::bind(field_ptr!(us .as_pointer() , __base) ) , )
                            }) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_193));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            let __object = field_ptr!(us.as_pointer(), __base);
                            temporary!(
                                __tmp_195,
                                std_filesystem_path::constructor_7(
                                    __tmp_195.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"y"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::count ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_195.as_pointer() ) , )
                        }) as u64
                    },
                ) {
                    (__tmp_192, mut __tmp_194) => {
                        __tmp_192.with_mut(|__v: &mut Stream| __v.put(__tmp_194));
                        (__tmp_192).clone()
                    }
                },
                {
                    ({
                        let __object = temporary!(
                            __tmp_197 =
                                Rc::new(RefCell::new(<std_hash_std_filesystem_path_>::default()))
                        );
                        temporary!(
                            __tmp_198,
                            std_filesystem_path::constructor_7(
                                __tmp_198.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"a//b"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        std_hash_std_filesystem_path_::operator_call(
                            LvalueRef::bind(__object),
                            LvalueRef::bind(__tmp_198.as_pointer()),
                        )
                    }) == ({
                        temporary!(
                            __tmp_199,
                            std_filesystem_path::constructor_7(
                                __tmp_199.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"a/b"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        hash_value_13(LvalueRef::bind(__tmp_199.as_pointer()))
                    })
                },
            ) {
                (__tmp_191, mut __tmp_196) => {
                    __tmp_191.with_mut(|__v: &mut Stream| __v.put(__tmp_196));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(str, Vec<i8>, |str| ({
        std_filesystem_path::to_Veci8(LvalueRef::bind(p.as_pointer()), str.clone())
    }));
    let mut cs: Ptr<i8> = { std_filesystem_path::c_str(LvalueRef::bind(p.as_pointer())) };
    {
        {
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*str.borrow()))));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(cs)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        q,
        std_filesystem_path::constructor_3(RvalueRef::bind(p.as_pointer()))
    );
    match (({
        operator_shl_64(
            LvalueRef::bind({
                let mut __tmp_201 =
                    { { std_filesystem_path::empty(LvalueRef::bind(p.as_pointer())) } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_201));
                libcc2rs::cout()
            }),
            LvalueRef::bind(q.as_pointer()),
        )
    })
    .as_pointer(),)
    {
        (__tmp_200,) => {
            __tmp_200.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        swap_71(
            LvalueRef::bind(p.as_pointer()),
            LvalueRef::bind(q.as_pointer()),
        )
    };
    match (({
        operator_shl_64(
            LvalueRef::bind(
                ({
                    operator_shl_64(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind(p.as_pointer()),
                    )
                })
                .as_pointer(),
            ),
            LvalueRef::bind(q.as_pointer()),
        )
    })
    .as_pointer(),)
    {
        (__tmp_202,) => {
            __tmp_202.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let is: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_203: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_203 = Rc::new(RefCell::new({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"\"quoted \\\" name\" plain"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref()),
            ),
            (Stream::IN) | Stream::IN,
        )
    }));
    let _dtor_is = DestroyGuard::new(&is);
    object!(r1, std_filesystem_path::constructor_1());
    object!(r2, std_filesystem_path::constructor_1());
    operator_shr_65(
        LvalueRef::bind(
            ({
                operator_shr_65(
                    LvalueRef::bind(is.as_pointer()),
                    LvalueRef::bind(r1.as_pointer()),
                )
            })
            .as_pointer(),
        ),
        LvalueRef::bind(r2.as_pointer()),
    );
    match (({
        operator_shl_64(
            LvalueRef::bind(
                ({
                    operator_shl_64(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind(r1.as_pointer()),
                    )
                })
                .as_pointer(),
            ),
            LvalueRef::bind(r2.as_pointer()),
        )
    })
    .as_pointer(),)
    {
        (__tmp_204,) => {
            __tmp_204.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(mut parts, CxxVector<std_filesystem_path>, |parts| {
        temporary!(__tmp_205: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_206: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::construct_range(
            parts,
            (temporary!(__tmp_205, {
                std_filesystem_path::begin(LvalueRef::bind(p.as_pointer()), __tmp_205.as_pointer())
            }))
            .bind_parameter_object(),
            (temporary!(__tmp_206, {
                std_filesystem_path::end(LvalueRef::bind(p.as_pointer()), __tmp_206.as_pointer())
            }))
            .bind_parameter_object(),
            (),
        )
    });
    {
        temporary!(__tmp_210: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_211: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_208 = { ((parts).size()) as u64 };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_208));
                    libcc2rs::cout()
                },
                {
                    ({
                        temporary!(__tmp_210, {
                            std_filesystem_path::begin(
                                LvalueRef::bind(p.as_pointer()),
                                __tmp_210.as_pointer(),
                            )
                        });
                        temporary!(__tmp_211, {
                            std_filesystem_path::end(
                                LvalueRef::bind(p.as_pointer()),
                                __tmp_211.as_pointer(),
                            )
                        });
                        distance_101(
                            ParameterObject::bind(__tmp_210.as_pointer()),
                            ParameterObject::bind(__tmp_211.as_pointer()),
                        )
                    }) as i64
                },
            ) {
                (__tmp_207, mut __tmp_209) => {
                    __tmp_207.with_mut(|__v: &mut Stream| __v.put(__tmp_209));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_214: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_215: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_218: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_217: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_213 = {
                        {
                            temporary!(
                                __tmp_214,
                                std_filesystem_path::constructor_8(
                                    __tmp_214.as_pointer(),
                                    Ptr::<i32>::from_string_literal(&[
                                        119 as i32, 233 as i32, 0 as i32,
                                    ]),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            temporary!(
                                __tmp_215,
                                std_filesystem_path::constructor_7(
                                    __tmp_215.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"w\xc3\xa9"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            operator_eq_14(
                                LvalueRef::bind(__tmp_214.as_pointer()),
                                LvalueRef::bind(__tmp_215.as_pointer()),
                            )
                        }
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_213));
                    libcc2rs::cout()
                },
                {
                    ({
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(temporary!(__tmp_217,   { std_filesystem_path::wstring ( LvalueRef::bind(temporary!(__tmp_218, std_filesystem_path::constructor_7(__tmp_218.as_pointer(), Ptr::<i8 >::from_string_literal(b"w\xc3\xa9" ) , std_filesystem_path_format_auto_format ) )) , __tmp_217.as_pointer() , ) }   )) , )
                    }) as u64
                },
            ) {
                (__tmp_212, mut __tmp_216) => {
                    __tmp_212.with_mut(|__v: &mut Stream| __v.put(__tmp_216));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    if {
        temporary!(__tmp_219: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({ std_filesystem_path::has_extension(LvalueRef::bind(p.as_pointer())) })
            && ({
                temporary!(
                    __tmp_219,
                    std_filesystem_path::constructor_7(
                        __tmp_219.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"foo"),
                        std_filesystem_path_format_auto_format
                    )
                );
                operator_ne_60(
                    LvalueRef::bind(p.as_pointer()),
                    LvalueRef::bind(__tmp_219.as_pointer()),
                )
            })
    } {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"ok")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    0
}
pub fn distance_between_102(
    first: ParameterObject<std_filesystem_path_iterator>,
    last: ParameterObject<std_filesystem_path_iterator>,
    _a2: InputIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    let mut n: isize = 0_isize;
    'loop_: while {
        operator_ne_70(
            LvalueRef::bind((first).clone()),
            LvalueRef::bind((last).clone()),
        )
    } {
        'for_body: {
            n.prefix_inc();
        }
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind((first).clone()));
    }
    return n;
}
pub fn distance_101(
    first: ParameterObject<std_filesystem_path_iterator>,
    last: ParameterObject<std_filesystem_path_iterator>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    return {
        temporary!(__tmp_220: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_221: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_220 = Rc::new(RefCell::new((*first.upgrade().deref()).clone())));
            temporary!(__tmp_221 = Rc::new(RefCell::new((*last.upgrade().deref()).clone())));
            distance_between_102(
                ParameterObject::bind(__tmp_220.as_pointer()),
                ParameterObject::bind(__tmp_221.as_pointer()),
                InputIteratorTag,
            )
        }
    };
}
pub fn allocator_allocate_103(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_104(
    self_: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_filesystem_path> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_filesystem_path> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_105(
    self_: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_max_size_106(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_107(_a0: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_108(
    _a0: LvalueRef<Const<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(16usize as u64)
        as usize;
}
pub fn allocator_construct_109(
    _a0: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut object: Ptr<std_filesystem_path>,
    args: LvalueRef<Const<std_filesystem_path>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_filesystem_path>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_110(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_111(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut object: Ptr<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    args: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std_shared_ptr_std_filesystem___cpp2rust_directory_>();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_9(
            __p.clone(),
            LvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_112(
    _a0: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut object: Ptr<std_filesystem_path>,
    args: RvalueRef<std_filesystem_path>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_filesystem_path>();
        std_filesystem_path::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_113(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: RvalueRef<Vec<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn allocator_construct_114(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut object: Ptr<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    args: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std_shared_ptr_std_filesystem___cpp2rust_directory_>();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_11(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_destroy_115(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_116(
    _a0: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut object: Ptr<std_filesystem_path>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_117(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut object: Ptr<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
) {
    let _a0 = _a0.as_pointer();
    {
        <std_shared_ptr_std_filesystem___cpp2rust_directory_ as Destructible>::destroy(
            LvalueRef::bind((object).clone()),
        )
    };
}
pub fn allocator_operator_EqualEqual_118(
    _a0: LvalueRef<Const<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn basic_string_swap_68(self_: LvalueRef<Vec<i8>>, other: LvalueRef<Vec<i8>>) {
    let self_ = self_.as_pointer();
    let other = other.as_pointer();
    swap(
        ((self_).clone()).bind_lvalue(),
        ((other).clone()).bind_lvalue(),
    );
}
pub fn basic_string_construct_66(
    __return: Ptr<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let view = view.const_cast();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_222 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_223 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __v = Vec::with_capacity((__tmp_223) + 1);
        (__tmp_222).with_slice(__tmp_223, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_operator_PlusEqual_67(
    self_: LvalueRef<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let view = view.const_cast();
    return LvalueRef::bind({
        let mut __tmp_224 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_225 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let __s = (__tmp_224).with_slice(__tmp_225, |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        (self_).clone()
    });
}
pub fn char_traits_eq_34(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_eq_37(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_eq_39(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_eq_42(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
impl Swappable for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_filesystem_path__true_
{
    type IndirectionResult = LvalueRef<Const<std_filesystem_path>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_filesystem_path__true_
{
    type IndirectionResult = LvalueRef<Const<std_filesystem_path>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_filesystem_path_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_filesystem_path_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_filesystem_path__true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_filesystem_path__true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_shared_ptr_std_filesystem___cpp2rust_directory_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_9(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_filesystem_path::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Swappable for std_filesystem_path_iterator {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_filesystem_path_iterator {
    type IndirectionResult = LvalueRef<Const<std_filesystem_path>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_filesystem_path_iterator {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_5(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_filesystem_path_iterator {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        Self::operator_post_inc_6(LvalueRef::bind((a).clone()), __return.clone(), 0);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_11(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path_iterator {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_filesystem_path_iterator
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_eq_69(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_filesystem_path_iterator
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_ne_70(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path_iterator {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_filesystem_path_iterator::constructor_5(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Self>,)> for std_filesystem_path {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_std_filesystem_filesystem_error___state_ {}
libcc2rs::foreign_struct!(std_is_array_std_filesystem_filesystem_error___state_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_std_filesystem___cpp2rust_directory_ {}
libcc2rs::foreign_struct!(std_is_array_std_filesystem___cpp2rust_directory_);
impl CopyAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_const_std_filesystem_filesystem_error___state_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_filesystem_filesystem_error___state_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_filesystem_filesystem_error___state_::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = num_0.with(|_| ());
    let _ = den_2.with(|_| ());
    let _ = num_4.with(|_| ());
    let _ = den_5.with(|_| ());
    let _ = is_steady_11.with(|_| ());
    let _ = is_steady_12.with(|_| ());
    let _ = npos_40.with(|_| ());
    let _ = npos_43.with(|_| ());
    let _ = npos_45.with(|_| ());
    let _ = preferred_separator_58.with(|_| ());
}
