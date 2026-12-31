extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_0: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(( { duration_cast_0 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_1: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { duration_cast_1 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_1__1000000000__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000000000__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = other.with(|__s| __s.count_);
            field!(this, count_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_2: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_2 =
                            Rc::new(RefCell::new(({ std_chrono_duration_values_long_::zero() })))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_1__1000__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_1__1000__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_3: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_3 =
                            Rc::new(RefCell::new(({ std_chrono_duration_values_long_::zero() })))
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
        field!(this, count_).write(((count.read()) as i64));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_1__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return this .with(|__s| __s . since_epoch_ ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return this .with(|__s| __s . since_epoch_ ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_duration_values_long_ {}
impl std_chrono_duration_values_long_ {
    pub fn zero() -> i64 {
        return 0_i64;
    }
}
pub fn duration_cast_2(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_4: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new(
                        (if ((1000000000 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((1 as i64) as i64) })
                        } else {
                            if ((1 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1000000000 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind((d ).clone()) , )
                                        }) as i64)
                                    } * { ((1 as i64) as i64) })
                                } / { ((1000000000 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_0(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_5: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_5 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_1__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((1000000000 as i64) as i64) })
                        } else {
                            if ((1000000000 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_1__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((1000000000 as i64) as i64) })
                                } / { ((1 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_3(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_6: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_6 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((1 as i64) as i64) })
                        } else {
                            if ((1 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind((d ).clone()) , )
                                        }) as i64)
                                    } * { ((1 as i64) as i64) })
                                } / { ((1 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_1(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_7: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_7 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_1__1000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((1000000 as i64) as i64) })
                        } else {
                            if ((1000000 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_1__1000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1000__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((1000000 as i64) as i64) })
                                } / { ((1 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
pub fn operator_add_4(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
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
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_9 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } + {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_10 = Rc::new(RefCell::new(b.read()))
                                    )),
                                )
                            })
                        })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_5(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_12: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_11 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_12 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } - {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_13 = Rc::new(RefCell::new(b.read()))
                                    )),
                                )
                            })
                        })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_cmp_6(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_14: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_14 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_15 = Rc::new(RefCell::new(b.read()))),
                ))
            }),
        ))
    };
}
pub fn operator_cmp_7(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_16: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_16 = Rc::new(RefCell::new(a.read()))
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_17 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_8(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_18: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_18 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(
                        __tmp_19,
                        std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_3(
                            __tmp_19.as_pointer(),
                            LvalueRef::bind((b).clone())
                        )
                    ),
                ))
            }),
        ))
    };
}
pub fn ceil_9(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new(
        ({ duration_cast_1(LvalueRef::bind((d).clone())) }),
    ));
    if libcc2rs::is_lt(
        ({
            operator_cmp_8(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind((d).clone()),
            )
        }),
    ) {
        return {
            temporary!(__tmp_20: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_20 = Rc::new(RefCell::new(
                            (({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(t.as_pointer()),
                                )
                            }) + 1_i64)
                        ))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    return (*t.borrow());
}pub fn operator_add_10 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_22: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(( { temporary!(__tmp_22 = Rc::new(RefCell::new(( { std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) } ) ))); operator_add_4 ( LvalueRef ::bind ( __tmp_22.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) } ) ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_11(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_23: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_23 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            temporary!(
                __tmp_24 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_sub_5(
                LvalueRef::bind(__tmp_23.as_pointer()),
                LvalueRef::bind(__tmp_24.as_pointer()),
            )
        })
    };
}
pub fn operator_cmp_12(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_25: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_25 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            temporary!(
                __tmp_26 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_cmp_6(
                LvalueRef::bind(__tmp_25.as_pointer()),
                LvalueRef::bind(__tmp_26.as_pointer()),
            )
        })
    };
}
pub fn __read_clock_13(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let time: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_27 = { (time.as_pointer()) };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw((id))) {
            Ok(__ts) => {
                (__tmp_27).with_mut(|__t| {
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
        temporary!(__tmp_28: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_28 = Rc::new(RefCell::new(
                        ((({ (*time.borrow()).tv_sec } as i64) * 1000000000_i64) + {
                            (*time.borrow()).tv_nsec
                        })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
libcc2rs::shared_static!(
    pub static is_steady_14: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_system_clock {}
impl std_chrono_system_clock {
    pub fn now ( ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_29: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(( { __read_clock_13 ( libc::CLOCK_REALTIME , ) } ) ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let t = t.const_cast();
        return {
            temporary!(__tmp_31: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_30: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_30 = Rc::new(RefCell::new(
                        ({
                            temporary!(
                                __tmp_31 = Rc::new(RefCell::new(
                                    ({
                                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , )
                                    })
                                ))
                            );
                            duration_cast_2(LvalueRef::bind(__tmp_31.as_pointer()))
                        })
                    ))
                )))
            }) as ::libc::time_t)
        };
    }    pub fn from_time_t ( t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        let t: Value<::libc::time_t> = Rc::new(RefCell::new(t));
        return {
            temporary!(__tmp_33: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_32: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_32, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_32.as_pointer(), LvalueRef::bind(temporary!(__tmp_33, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_33.as_pointer(), LvalueRef::bind((t .as_pointer() ).reinterpret_cast::<i64 >() )) ) )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
libcc2rs::shared_static!(
    pub static is_steady_15: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_steady_clock {}
impl std_chrono_steady_clock {
    pub fn now ( ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_34: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_34 = Rc::new(RefCell::new(( { __read_clock_13 ( libc::CLOCK_MONOTONIC , ) } ) ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(__p.clone()));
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
impl Polymorphic for std_exception {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_exception>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn __cpp2rust_invoke_memfun_deref_16(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<W>, i32, LvalueRef<i32>)>>>,
    object: RvalueRef<Ptr<W>>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<Ptr<i32>>,
) {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    ({
        (f.read()).call(
            LvalueRef::bind((object.read())),
            (args_2.read()),
            LvalueRef::bind(({ (*args_3.upgrade().deref()).clone() })),
        )
    });
    return;
}
pub fn __invoke_17(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
pub fn __invoke_18(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
pub fn __invoke_19(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
pub fn __invoke_20(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<W>, i32, LvalueRef<i32>)>>>,
    args_1: RvalueRef<Ptr<W>>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<Ptr<i32>>,
) {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        {
            {
                ({
                    __cpp2rust_invoke_memfun_deref_16(
                        RvalueRef::bind((f).clone()),
                        RvalueRef::bind((args_1).clone()),
                        RvalueRef::bind((args_2).clone()),
                        RvalueRef::bind((args_3).clone()),
                    )
                });
                return;
            }
        }
    }
}
pub fn __invoke_21(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
pub fn __invoke_22(
    f: RvalueRef<FnPtr<fn(LvalueRef<std_mutex>, LvalueRef<std_mutex>)>>,
    args_1: LvalueRef<std_mutex>,
    args_2: LvalueRef<std_mutex>,
) {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        ({
            ({ (*f.upgrade().deref()).clone() }).call(
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        });
        return;
    }
}
pub fn __invoke_23(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_int_ {}
impl std_less_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } < { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_24 {
    #[offset(0)]
    pub __low: u32,
    #[offset(4)]
    pub __high: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct __atomic_wide_counter {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl __atomic_wide_counter {
    pub fn __value64(this: Ptr<Self>) -> Ptr<u64> {
        this.reinterpret_cast()
    }
    pub fn __value32(this: Ptr<Self>) -> Ptr<anon_24> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct __pthread_internal_list {
    #[offset(0)]
    #[byte_size(8)]
    pub __prev: Ptr<__pthread_internal_list>,
    #[offset(8)]
    #[byte_size(8)]
    pub __next: Ptr<__pthread_internal_list>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct __pthread_mutex_s {
    #[offset(0)]
    pub __lock: i32,
    #[offset(4)]
    pub __count: u32,
    #[offset(8)]
    pub __owner: i32,
    #[offset(12)]
    pub __nusers: u32,
    #[offset(16)]
    pub __kind: i32,
    #[offset(20)]
    pub __spins: i16,
    #[offset(22)]
    pub __elision: i16,
    #[offset(24)]
    #[byte_size(16)]
    pub __list: __pthread_internal_list,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct __pthread_rwlock_arch_t {
    #[offset(0)]
    pub __readers: u32,
    #[offset(4)]
    pub __writers: u32,
    #[offset(8)]
    pub __wrphase_futex: u32,
    #[offset(12)]
    pub __writers_futex: u32,
    #[offset(16)]
    pub __pad3: u32,
    #[offset(20)]
    pub __pad4: u32,
    #[offset(24)]
    pub __cur_writer: i32,
    #[offset(28)]
    pub __shared: i32,
    #[offset(32)]
    pub __rwelision: i8,
    #[offset(33)]
    #[byte_size(7)]
    #[array_len(7)]
    pub __pad1: Box<[u8]>,
    #[offset(40)]
    pub __pad2: u64,
    #[offset(48)]
    pub __flags: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct __pthread_cond_s {
    #[offset(0)]
    #[byte_size(8)]
    pub __wseq: __atomic_wide_counter,
    #[offset(8)]
    #[byte_size(8)]
    pub __g1_start: __atomic_wide_counter,
    #[offset(16)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_refs: Box<[u32]>,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_size: Box<[u32]>,
    #[offset(32)]
    pub __g1_orig_size: u32,
    #[offset(36)]
    pub __wrefs: u32,
    #[offset(40)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_signals: Box<[u32]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<std_mutex>,
        rest: LvalueRef<std_mutex>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__std_mutex_ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__std_mutex_ref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<std_mutex>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std_mutex_ref_>
    for std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__std_mutex_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_>
    for std___cpp2rust_tuple_elements_1__std_mutex_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__std_mutex_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_mutex_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__std_mutex_ref_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_ {}
impl std___cpp2rust_tuple_elements_1__std_mutex_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<std_mutex>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__std_mutex_ref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<std_mutex>,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__std_mutex_ref_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__std_mutex_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__std_mutex_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__std_mutex_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_mutex_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__std_mutex_ref_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__std_mutex_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<Ptr<W>>,
        rest_2: RvalueRef<i32>,
        rest_3: RvalueRef<Ptr<i32>>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest_2).clone()),
            RvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__,
    #[offset(16)]
    #[byte_size(8)]
    pub element: Ptr<W>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>(offset_of_field!(std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>(offset_of_field!(std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>(offset_of_field!(std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>(offset_of_field!(std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>(offset_of_field!(std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>(offset_of_field!(std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__, __base)))
    }
}
impl std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__::constructor_7(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write({ (*_a0.upgrade().deref()).element.clone() });
    }
}
impl std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<Ptr<i32>>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__,
    #[offset(8)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__::constructor_7(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write({ (*_a0.upgrade().deref()).element });
    }
}
impl std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<Ptr<i32>>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write((*first.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ _a0.read().__base });
        field!(this, element).write({ (*_a0.upgrade().deref()).element.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_3_ {}
impl std___cpp2rust_tuple_elements_3_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_3_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1__2_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1_ {}
pub fn __cpp2rust_element_25(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>,
) -> LvalueRef<Ptr<W>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_26(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_27(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>,
) -> LvalueRef<Ptr<i32>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_28(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_>,
) -> LvalueRef<std_mutex> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_29(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_mutex_ref_>,
) -> LvalueRef<std_mutex> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_30(
    elements: LvalueRef<
        Const<std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__>,
    >,
) -> LvalueRef<Const<Ptr<W>>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_31(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int__std_reference_wrapper_int__>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_32(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_2__std_reference_wrapper_int__>>,
) -> LvalueRef<Const<Ptr<i32>>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_tuple__ {}
impl std_tuple__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
    }
}
impl Default for std_tuple__ {
    fn default() -> Self {
        { std_tuple__ {} }
    }
}
impl std_tuple_std_mutex_ref__std_mutex_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        values_0: LvalueRef<std_mutex>,
        values_1: LvalueRef<std_mutex>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_std_mutex_ref__std_mutex_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__std_mutex_ref__std_mutex_ref_,
}
impl std_tuple_W_ptr__int__std_reference_wrapper_int__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<Ptr<W>>,
        values_1: RvalueRef<i32>,
        values_2: RvalueRef<Ptr<i32>>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.as_pointer();
        std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
            RvalueRef::bind((values_2).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std_tuple_W_ptr__int__std_reference_wrapper_int__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __elements: std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__,
}
impl std_tuple_W_ptr__int__std_reference_wrapper_int__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__W_ptr__int__std_reference_wrapper_int__::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
    fn __assign_28_struct_W_ptr_int_class_std_reference_wrapper_int__0_1_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_W_ptr__int__std_reference_wrapper_int__>>,
        mut _a1: std___cpp2rust_indices_0__1__2_,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs =
                (({ __cpp2rust_element_30(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .const_cast()
                    .read());
            ({ __cpp2rust_element_25(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            {
                let __rhs = (({
                    __cpp2rust_element_31(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __elements),
                        __base
                    )))
                })
                .const_cast()
                .read());
                ({
                    __cpp2rust_element_26(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __elements),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
                let __rhs = (*({
                    __cpp2rust_element_32(LvalueRef::bind(field_ptr!(
                        field_ptr!(field_ptr!(other, __elements), __base),
                        __base
                    )))
                })
                .const_cast()
                .upgrade()
                .deref())
                .clone();
                ({
                    __cpp2rust_element_27(LvalueRef::bind(field_ptr!(
                        field_ptr!(field_ptr!(this, __elements), __base),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs)
            }
        };
    }
    fn __assign_moved_29_struct_W_ptr_int_class_std_reference_wrapper_int__0_1_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__>,
        mut _a1: std___cpp2rust_indices_0__1__2_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            let __rhs =
                (({ __cpp2rust_element_25(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer()
                    .read());
            ({ __cpp2rust_element_25(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            {
                let __rhs = (({
                    __cpp2rust_element_26(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __elements),
                        __base
                    )))
                })
                .as_pointer()
                .read());
                ({
                    __cpp2rust_element_26(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __elements),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
                let __rhs = (*({
                    __cpp2rust_element_27(LvalueRef::bind(field_ptr!(
                        field_ptr!(field_ptr!(other, __elements), __base),
                        __base
                    )))
                })
                .as_pointer()
                .upgrade()
                .deref())
                .clone();
                ({
                    __cpp2rust_element_27(LvalueRef::bind(field_ptr!(
                        field_ptr!(field_ptr!(this, __elements), __base),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs)
            }
        };
    }
}
impl CopyAssignable for std_tuple_W_ptr__int__std_reference_wrapper_int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_W_ptr__int__std_reference_wrapper_int__>>,
    ) -> LvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        ({
            std_tuple_W_ptr__int__std_reference_wrapper_int__::__assign_28_struct_W_ptr_int_class_std_reference_wrapper_int__0_1_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1__2_ >::default() , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_tuple_W_ptr__int__std_reference_wrapper_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__>,
    ) -> LvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_W_ptr__int__std_reference_wrapper_int__::__assign_moved_29_struct_W_ptr_int_class_std_reference_wrapper_int__0_1_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1__2_ >::default() , )
        });
        return LvalueRef::bind((this).clone());
    }
}
pub fn get_33(
    t: LvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__>,
) -> LvalueRef<Ptr<W>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_25(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_34(t: LvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_26(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_35(
    t: LvalueRef<std_tuple_W_ptr__int__std_reference_wrapper_int__>,
) -> LvalueRef<Ptr<i32>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_27(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_36(t: LvalueRef<std_tuple_std_mutex_ref__std_mutex_ref_>) -> LvalueRef<std_mutex> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_28(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_37(t: LvalueRef<std_tuple_std_mutex_ref__std_mutex_ref_>) -> LvalueRef<std_mutex> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_29(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn __cpp2rust_apply_38(
    f: RvalueRef<FnPtr<fn(LvalueRef<std_mutex>, LvalueRef<std_mutex>)>>,
    t: LvalueRef<std_tuple_std_mutex_ref__std_mutex_ref_>,
    mut _a2: std___cpp2rust_indices_0__1_,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    ({
        __invoke_22(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_36(LvalueRef::bind((t).clone())) }).as_pointer()),
            LvalueRef::bind(({ get_37(LvalueRef::bind((t).clone())) }).as_pointer()),
        )
    });
    return;
}
pub fn apply_39(
    f: RvalueRef<FnPtr<fn(LvalueRef<std_mutex>, LvalueRef<std_mutex>)>>,
    t: LvalueRef<std_tuple_std_mutex_ref__std_mutex_ref_>,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    ({
        __cpp2rust_apply_38(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    });
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_40(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_41(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_42(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_43(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_44(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc((*args.upgrade().deref()).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_45(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return ({
            __cpp2rust_new_node_41(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_46(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return ({
            __cpp2rust_new_node_44(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_47(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<Vec<i8>>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_48(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_49(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_50(
    __return: Ptr<CxxAllocator<Vec<i8>>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_51(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_52(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_53(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_54(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_55(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_56(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_57(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_58(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_59(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
libcc2rs::shared_static!(
    pub static memory_order_seq_cst_60: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_seq_cst));
);
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<bool>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_bool_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_atomic_object_bool_,
}
impl Upcast<std___cpp2rust_atomic_object_bool_>
    for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>,
    ) -> Ptr<std___cpp2rust_atomic_object_bool_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>
    for std___cpp2rust_atomic_object_bool_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_bool_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>(offset_of_field!(std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__, __base)))
    }
}
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load(
            ({
                std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
        );
    }
    pub fn store(this: LvalueRef<Self>, mut value: bool, mut _a1: std_memory_order) {
        let this = this.as_pointer();
        ::libcc2rs::atomic_store(
            ({
                std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
            value,
        );
    }
}
impl Default for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
                __base: <std___cpp2rust_atomic_object_bool_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_atomic_object_bool_ {
    #[offset(0)]
    value_: bool,
}
impl std___cpp2rust_atomic_object_bool_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<bool>) {
        let value = value.as_pointer();
        field!(this, value_).write((value.read()));
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<bool> {
        let this = this.const_cast();
        return (field_ptr!(this, value_));
    }
}
impl Default for std___cpp2rust_atomic_object_bool_ {
    fn default() -> Self {
        { std___cpp2rust_atomic_object_bool_ { value_: false } }
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_atomic_bool_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
}
impl Upcast<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>
    for std_atomic_bool_
{
    fn upcast(
        __p: Ptr<std_atomic_bool_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_atomic_bool_>
    for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>,
    ) -> Ptr<std_atomic_bool_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_atomic_bool_>(offset_of_field!(std_atomic_bool_, __base))
        })
    }
}
impl Upcast<std___cpp2rust_atomic_object_bool_> for std_atomic_bool_ {
    fn upcast(__p: Ptr<std_atomic_bool_>) -> Ptr<std___cpp2rust_atomic_object_bool_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_atomic_bool_> for std___cpp2rust_atomic_object_bool_ {
    fn downcast(__p: Ptr<std___cpp2rust_atomic_object_bool_>) -> Ptr<std_atomic_bool_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>(offset_of_field!(std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__, __base)).derived_ptr::<std_atomic_bool_>(offset_of_field!(std_atomic_bool_, __base)))
    }
}
impl std_atomic_bool_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: bool) {
        let value: Value<bool> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
}
impl Default for std_atomic_bool_ {
    fn default() -> Self {
        {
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_runtime_error {
    fn upcast(__p: Ptr<std_runtime_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_runtime_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
        })
    }
}
impl Polymorphic for std_runtime_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_runtime_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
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
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(__p.clone()));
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
impl Polymorphic for std_error_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_error_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
        return (this == (other));
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(this), &(other)));
    }
}
impl std_error_condition {
    pub fn constructor_3_1(this: Ptr<Self>, mut e: std_errc) {
        this.write(({ make_error_condition_62(e) }));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
        ({
            std_error_condition::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ generic_category_63() }).const_cast()),
            )
        });
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.value_);
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.category_.clone()));
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std_error_category::message_virtual(
                LvalueRef::bind(this.with(|__s| __s.category_.clone())),
                __return.clone(),
                this.with(|__s| __s.value_),
            )
        });
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) != 0);
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        {
            std_error_condition {
                value_: 0,
                category_: (({ generic_category_63() }).const_cast()),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
        ({
            std_error_code::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ system_category_64() }).const_cast()),
            )
        });
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.value_);
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.category_.clone()));
    }
    pub fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.const_cast();
        return ({
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(this.with(|__s| __s.category_.clone())),
                this.with(|__s| __s.value_),
            )
        });
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std_error_category::message_virtual(
                LvalueRef::bind(this.with(|__s| __s.category_.clone())),
                __return.clone(),
                this.with(|__s| __s.value_),
            )
        });
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) != 0);
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        {
            std_error_code {
                value_: 0,
                category_: (({ system_category_64() }).const_cast()),
            }
        }
    }
}
pub fn make_error_condition_62(mut e: std_errc) -> std_error_condition {
    return {
        let __v: Value<std_error_condition> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_condition::constructor_2(
            __v.as_pointer(),
            (e as i32),
            LvalueRef::bind(({ generic_category_63() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_eq_65(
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
    }) && ({ ({ std_error_condition::value(LvalueRef::bind((a).clone())) }) } == {
        ({ std_error_condition::value(LvalueRef::bind((b).clone())) })
    });
}
pub fn operator_eq_66(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_error_category::equivalent_8_virtual(
            LvalueRef::bind(
                ({ std_error_code::category(LvalueRef::bind((a).clone())) }).const_cast(),
            ),
            ({ std_error_code::value(LvalueRef::bind((a).clone())) }),
            LvalueRef::bind((b).clone()),
        )
    }) || ({
        std_error_category::equivalent_9_virtual(
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((b).clone())) }).const_cast(),
            ),
            LvalueRef::bind((a).clone()),
            ({ std_error_condition::value(LvalueRef::bind((b).clone())) }),
        )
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
            temporary!(__tmp_35: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_35 = Rc::new(RefCell::new(
                        ({
                            std_error_category::default_error_condition_virtual(
                                LvalueRef::bind(this.clone()),
                                code,
                            )
                        })
                    ))
                );
                operator_eq_65(
                    LvalueRef::bind(__tmp_35.as_pointer()),
                    LvalueRef::bind((condition).clone()),
                )
            })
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
        }) && ({ ({ std_error_code::value(LvalueRef::bind((code).clone())) }) } == {
            condition
        });
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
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
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_error_category> for std___cpp2rust_generic_category {
    fn upcast(__p: Ptr<std___cpp2rust_generic_category>) -> Ptr<std_error_category> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_generic_category> for std_error_category {
    fn downcast(__p: Ptr<std_error_category>) -> Ptr<std___cpp2rust_generic_category> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_generic_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_generic_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            let mut __bytes = (libcc2rs::c_strerror((code))).to_c_bytes();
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
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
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
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_error_category> for std___cpp2rust_system_category {
    fn upcast(__p: Ptr<std___cpp2rust_system_category>) -> Ptr<std_error_category> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_system_category> for std_error_category {
    fn downcast(__p: Ptr<std_error_category>) -> Ptr<std___cpp2rust_system_category> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_system_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_system_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            let mut __bytes = (libcc2rs::c_strerror((code))).to_c_bytes();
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
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind(({ generic_category_63() }).const_cast()),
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
pub fn generic_category_63() -> LvalueRef<Const<std_error_category>> {
    let _ = category_67.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_67.with(|v| v.as_pointer()), __base));
}
pub fn system_category_64() -> LvalueRef<Const<std_error_category>> {
    let _ = category_68.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_68.with(|v| v.as_pointer()), __base));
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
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
impl Upcast<std_runtime_error> for std_system_error {
    fn upcast(__p: Ptr<std_system_error>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_system_error> for std_runtime_error {
    fn downcast(__p: Ptr<std_runtime_error>) -> Ptr<std_system_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_system_error {
    fn upcast(__p: Ptr<std_system_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_system_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_system_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
        })
    }
}
impl Polymorphic for std_system_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_system_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
            temporary!(__tmp_36: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_36,
                    ({
                        std_error_code::message(
                            LvalueRef::bind(code.as_pointer()),
                            __tmp_36.as_pointer(),
                        )
                    })
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, code: std_error_code, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_38: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_37: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_37 = Rc::new(RefCell::new({
                        let mut __s = ({
                            let mut r = ({ (*what.upgrade().deref()).clone() });
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        });
                        __s.append_chars(
                            (*temporary!(
                                __tmp_38,
                                ({
                                    std_error_code::message(
                                        LvalueRef::bind(code.as_pointer()),
                                        __tmp_38.as_pointer(),
                                    )
                                })
                            )
                            .upgrade()
                            .deref())
                            .chars(),
                        );
                        __s
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut code: std_error_code, mut what: Ptr<i8>) {
        {
            temporary!(__tmp_39: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_39 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: Ptr<i8>,
    ) {
        let category = category.const_cast();
        {
            temporary!(__tmp_40: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_40 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_8(this: Ptr<Self>, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write(_a0.with(|__s| __s.code_.clone()));
    }
    pub fn constructor_9(this: Ptr<Self>, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
libcc2rs::shared_static!(
    static category_67: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_67.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static category_68: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_68.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<std___cpp2rust_thread_main>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std___cpp2rust_thread_main>,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_thread_main > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_thread_main > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std___cpp2rust_thread_main_ > = Rc::new(RefCell::new(<std_default_delete_std___cpp2rust_thread_main_ >::default() )) ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_thread_main>) {
        std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.as_pointer();
        let mut p: Ptr<std___cpp2rust_thread_main> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_thread_main>::null());
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_thread_main>::null());
    }
}
pub fn __cpp2rust_check_thread_69(mut error: i32) {
    if (error != 0) {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_system_error as ZeroInitialization>::zero_init());
                std_system_error::constructor_4(
                    __p.clone(),
                    error,
                    LvalueRef::bind(({ generic_category_63() }).const_cast()),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
}
pub fn __cpp2rust_system_time_70(
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::Timespec {
    let time = time.const_cast();
    let left: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        temporary!(__tmp_42: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_41 = Rc::new(RefCell::new(
                    ({
                        temporary!(
                            __tmp_42 = Rc::new(RefCell::new(({ std_chrono_steady_clock::now() })))
                        );
                        operator_sub_11(
                            LvalueRef::bind((time).clone()),
                            LvalueRef::bind(__tmp_42.as_pointer()),
                        )
                    })
                ))
            );
            duration_cast_3(LvalueRef::bind(__tmp_41.as_pointer()))
        })
    }));
    let ns: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        temporary!(__tmp_44: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_43 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(( { std_chrono_system_clock::now ( ) } ) )))) , )
                    })
                ))
            );
            duration_cast_3(LvalueRef::bind(__tmp_43.as_pointer()))
        })
    }));
    if {
        temporary!(__tmp_45: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::is_gt(
            ({
                temporary!(
                    __tmp_45 = Rc::new(RefCell::new(
                        ({ std_chrono_duration_long__std_ratio_1__1000000000__::zero() })
                    ))
                );
                operator_cmp_6(
                    LvalueRef::bind(left.as_pointer()),
                    LvalueRef::bind(__tmp_45.as_pointer()),
                )
            }),
        )
    } {
        std_chrono_duration_long__std_ratio_1__1000000000__::operator_add_assign(
            LvalueRef::bind(ns.as_pointer()),
            LvalueRef::bind(left.as_pointer()),
        );
    }
    let result: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    let __rhs = ((({
        std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(ns.as_pointer()))
    }) / 1000000000_i64) as ::libc::time_t);
    (*result.borrow_mut()).tv_sec = __rhs;
    let __rhs = (({
        std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(ns.as_pointer()))
    }) % 1000000000_i64);
    (*result.borrow_mut()).tv_nsec = __rhs;
    return (*result.borrow()).clone();
}pub fn __cpp2rust_deadline_71 ( time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let time = time.const_cast();
    return {
        temporary!(__tmp_46: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_46 = Rc::new(RefCell::new(({ std_chrono_steady_clock::now() }))));
            temporary!(
                __tmp_47 = Rc::new(RefCell::new(({ ceil_9(LvalueRef::bind((time).clone()),) })))
            );
            operator_add_10(
                LvalueRef::bind(__tmp_46.as_pointer()),
                LvalueRef::bind(__tmp_47.as_pointer()),
            )
        })
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_defer_lock_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_try_to_lock_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_adopt_lock_t {}
libcc2rs::shared_static!(
    pub static defer_lock_72: Value<std_defer_lock_t> =
        Rc::new(RefCell::new(<std_defer_lock_t>::default()));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_mutex {
    #[offset(0)]
    #[byte_size(40)]
    mutex_: PthreadMutex,
}
impl std_mutex {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, mutex_).write(Default::default());
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_69(libcc2rs::c_pthread_mutex_lock((field_ptr!(this, mutex_))))
        });
    }
    pub fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (libcc2rs::c_pthread_mutex_trylock((field_ptr!(this, mutex_))) == 0);
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_unlock((field_ptr!(this, mutex_)));
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadMutex> {
        let this = this.as_pointer();
        return (field_ptr!(this, mutex_));
    }
}
impl Destructible for std_mutex {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_destroy((field_ptr!(this, mutex_)));
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std_lock_guard_std_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_mutex>,
}
impl std_lock_guard_std_mutex_ {
    pub fn constructor_1(this: Ptr<Self>, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        ({
            std_mutex::lock(LvalueRef::bind(
                (this.with(|__s| __s.mutex_.clone())).clone(),
            ))
        });
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_mutex::unlock(LvalueRef::bind(
                (this.with(|__s| __s.mutex_.clone())).clone(),
            ))
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_lock_std_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_mutex>,
    #[offset(8)]
    owns_: bool,
}
impl std_unique_lock_std_mutex_ {
    pub fn constructor_2(this: Ptr<Self>, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        field!(this, owns_).write(false);
        ({ std_unique_lock_std_mutex_::lock(LvalueRef::bind(this.clone())) });
    }
    pub fn constructor_3(this: Ptr<Self>, mutex: LvalueRef<std_mutex>, mut _a1: std_defer_lock_t) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        field!(this, owns_).write(false);
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_unique_lock_std_mutex_::check(LvalueRef::bind(this.clone())) });
        ({ std_mutex::lock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        field!(this, owns_).write(true);
    }
    pub fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        ({ std_unique_lock_std_mutex_::check(LvalueRef::bind(this.clone())) });
        let __rhs = ({ std_mutex::try_lock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        field!(this, owns_).write(__rhs);
        return this.with(|__s| __s.owns_);
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !(this.with(|__s| __s.owns_)) {
            ({ __cpp2rust_check_thread_69(libc::EPERM) });
        }
        ({ std_mutex::unlock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        field!(this, owns_).write(false);
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std_mutex> {
        let this = this.as_pointer();
        let mut mutex: Ptr<std_mutex> = this.with(|__s| __s.mutex_.clone());
        field!(this, mutex_).write(Ptr::<std_mutex>::null());
        field!(this, owns_).write(false);
        return mutex;
    }
    pub fn owns_lock(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return this.with(|__s| __s.owns_);
    }
    pub fn mutex(this: LvalueRef<Const<Self>>) -> Ptr<std_mutex> {
        let this = this.const_cast();
        return this.with(|__s| __s.mutex_.clone());
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.mutex_.clone())).is_null() {
            ({ __cpp2rust_check_thread_69(libc::EPERM) });
        }
        if this.with(|__s| __s.owns_) {
            ({ __cpp2rust_check_thread_69(libc::EDEADLK) });
        }
    }
}
impl Destructible for std_unique_lock_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if this.with(|__s| __s.owns_) {
            ({ std_mutex::unlock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_lock_std_shared_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_shared_mutex>,
    #[offset(8)]
    owns_: bool,
}
impl std_unique_lock_std_shared_mutex_ {
    pub fn constructor_2(this: Ptr<Self>, mutex: LvalueRef<std_shared_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        field!(this, owns_).write(false);
        ({ std_unique_lock_std_shared_mutex_::lock(LvalueRef::bind(this.clone())) });
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_unique_lock_std_shared_mutex_::check(LvalueRef::bind(this.clone())) });
        ({ std_shared_mutex::lock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        field!(this, owns_).write(true);
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.mutex_.clone())).is_null() {
            ({ __cpp2rust_check_thread_69(libc::EPERM) });
        }
        if this.with(|__s| __s.owns_) {
            ({ __cpp2rust_check_thread_69(libc::EDEADLK) });
        }
    }
}
impl Destructible for std_unique_lock_std_shared_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if this.with(|__s| __s.owns_) {
            ({ std_shared_mutex::unlock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_lock_std_unique_lock_std_mutex__ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_unique_lock_std_mutex_>,
    #[offset(8)]
    owns_: bool,
}
impl std_unique_lock_std_unique_lock_std_mutex__ {
    pub fn constructor_2(this: Ptr<Self>, mutex: LvalueRef<std_unique_lock_std_mutex_>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        field!(this, owns_).write(false);
        ({ std_unique_lock_std_unique_lock_std_mutex__::lock(LvalueRef::bind(this.clone())) });
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_unique_lock_std_unique_lock_std_mutex__::check(LvalueRef::bind(this.clone())) });
        ({
            std_unique_lock_std_mutex_::lock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone())))
        });
        field!(this, owns_).write(true);
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !(this.with(|__s| __s.owns_)) {
            ({ __cpp2rust_check_thread_69(libc::EPERM) });
        }
        ({
            std_unique_lock_std_mutex_::unlock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone())))
        });
        field!(this, owns_).write(false);
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std_unique_lock_std_mutex_> {
        let this = this.as_pointer();
        let mut mutex: Ptr<std_unique_lock_std_mutex_> = this.with(|__s| __s.mutex_.clone());
        field!(this, mutex_).write(Ptr::<std_unique_lock_std_mutex_>::null());
        field!(this, owns_).write(false);
        return mutex;
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.mutex_.clone())).is_null() {
            ({ __cpp2rust_check_thread_69(libc::EPERM) });
        }
        if this.with(|__s| __s.owns_) {
            ({ __cpp2rust_check_thread_69(libc::EDEADLK) });
        }
    }
}
impl Destructible for std_unique_lock_std_unique_lock_std_mutex__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if this.with(|__s| __s.owns_) {
            ({
                std_unique_lock_std_mutex_::unlock(LvalueRef::bind(
                    this.with(|__s| __s.mutex_.clone()),
                ))
            });
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_thread_main {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_thread_main_VTable>,
}
pub struct std___cpp2rust_thread_main_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___cpp2rust_thread_main>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_thread_main>),
    pub __destroy: fn(Ptr<std___cpp2rust_thread_main>),
    pub run: fn(LvalueRef<std___cpp2rust_thread_main>),
}
impl std___cpp2rust_thread_main {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_main>(c"St22__cpp2rust_thread_main"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this| pure_virtual_call(),
    };
    pub fn run_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_thread_main {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_thread_main>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_thread_main {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_main>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_main>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(32)]
pub struct std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(16)]
    f_: FnPtr<fn()>,
    #[offset(24)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
                        __base
                    ),
                );
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__::run(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>(
                        offset_of_field!(
                            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
                            __base
                        ),
                    ),
            ))
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>(
                offset_of_field!(
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(_a0.with(|__s| __s.args_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        ({ __invoke_17(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(32)]
pub struct std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(16)]
    f_: FnPtr<fn()>,
    #[offset(24)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
                        __base
                    ),
                );
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__::run(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>(
                        offset_of_field!(
                            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
                            __base
                        ),
                    ),
            ))
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>(
                offset_of_field!(
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(_a0.with(|__s| __s.args_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        ({ __invoke_19(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
impl
    std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__
{
    pub fn constructor_1_1(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<W>, i32, LvalueRef<i32>)>>>,
        values_1: RvalueRef<Ptr<W>>,
        values_2: RvalueRef<i32>,
        values_3: RvalueRef<Ptr<i32>>,
    ) {
        let f = f.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.as_pointer();
        let values_3 = values_3.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__::__VTABLE_0));
        field!(this, f_).write((f.read()));
        std_tuple_W_ptr__int__std_reference_wrapper_int__::constructor_3_1(
            field_ptr!(this, args_),
            RvalueRef::bind((values_1).clone()),
            RvalueRef::bind((values_2).clone()),
            RvalueRef::bind((values_3).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(16)]
    f_: MemberFunctionPointer<FnPtr<fn(LvalueRef<W>, i32, LvalueRef<i32>)>>,
    #[offset(24)]
    #[byte_size(24)]
    args_: std_tuple_W_ptr__int__std_reference_wrapper_int__,
}
impl
    std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__
{
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>(c"St22__cpp2rust_thread_callIM1WFviRiEJPS0_iSt17reference_wrapperIiEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>(offset_of_field!(std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>(offset_of_field!(std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__, __base)); __p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>(offset_of_field!(std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, |  { std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>(offset_of_field!(std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__, __base))), ) },};
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main> for std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ {  fn upcast(__p: Ptr< std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ > ) -> Ptr< std___cpp2rust_thread_main >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__> for std___cpp2rust_thread_main {  fn downcast(__p: Ptr< std___cpp2rust_thread_main > ) -> Ptr< std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>(offset_of_field!(std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__, __base))) } }
impl Polymorphic for std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl
    std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__
{
    fn delete_virtual(
        __p: Ptr< std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl
    std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__
{
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl
    std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__
{
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__::call_3_0_1_2 ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0__1__2_ >::default() , )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__::__VTABLE_0));
        field!(this, f_).write(_a0.with(|__s| __s.f_.clone()));
        field!(this, args_).write(_a0.with(|__s| __s.args_.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__::__VTABLE_0));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
        std_tuple_W_ptr__int__std_reference_wrapper_int__::constructor_5(
            field_ptr!(this, args_),
            RvalueRef::bind(field_ptr!(_a0, args_)),
        );
    }
    fn call_3_0_1_2(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0__1__2_) {
        let this = this.as_pointer();
        ({
            __invoke_20(
                RvalueRef::bind(field_ptr!(this, f_)),
                RvalueRef::bind(
                    ({ get_33(LvalueRef::bind(field_ptr!(this, args_))) }).as_pointer(),
                ),
                RvalueRef::bind(
                    ({ get_34(LvalueRef::bind(field_ptr!(this, args_))) }).as_pointer(),
                ),
                RvalueRef::bind(
                    ({ get_35(LvalueRef::bind(field_ptr!(this, args_))) }).as_pointer(),
                ),
            )
        });
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<fn()>,
    #[offset(9)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
                        __base
                    ),
                );
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__::run(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>(
                        offset_of_field!(
                            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
                            __base
                        ),
                    ),
            ))
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>(
                offset_of_field!(
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(_a0.with(|__s| __s.args_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        ({ __invoke_21(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<fn()>,
    #[offset(9)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
                        __base
                    ),
                );
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__::run(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>(
                        offset_of_field!(
                            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
                            __base
                        ),
                    ),
            ))
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>(
                offset_of_field!(
                    std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(_a0.with(|__s| __s.args_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        ({ __invoke_23(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
pub fn __cpp2rust_run_thread_73(mut main: AnyPtr) -> AnyPtr {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(main .reinterpret_cast::<std___cpp2rust_thread_main>() ));
    ({
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            ({
                std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(owner .as_pointer() ) , )
            }),
        ))
    });
    return AnyPtr::default();
}
impl std_thread {
    pub fn constructor_2_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_std_thread_cpp_88_17__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_69 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_73) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_std_thread_cpp_103_21__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_69 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_73) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<W>, i32, LvalueRef<i32>)>>>,
        args_1: RvalueRef<Ptr<W>>,
        args_2: RvalueRef<i32>,
        args_3: RvalueRef<Ptr<i32>>,
    ) {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call_void__W_ptr__int__int_ref___W_ptr__int__std_reference_wrapper_int__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() ), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() ), RvalueRef::bind((args_3 ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_69 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_73) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_4(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_std_thread_cpp_118_17__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_69 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_73) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_5(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_std_thread_cpp_162_17__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_69 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_73) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
pub fn operator_eq_74(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_ == b.thread_);
}
pub fn operator_cmp_75(mut a: std_thread_id, mut b: std_thread_id) -> libcc2rs::StrongOrdering {
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.thread_), &(b.thread_)));
}
pub fn operator_shl_76(os: LvalueRef<Stream>, mut value: std_thread_id) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    if (value.thread_ == 0_u64) {
        return LvalueRef::bind({
            let __bytes = (Ptr::<i8>::from_string_literal(b"thread::id of a non-executing thread"))
                .to_c_u8_bytes();
            os.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            (os).clone()
        });
    }
    return LvalueRef::bind({
        let mut __tmp_48 = { value.thread_ };
        os.with_mut(|__v: &mut Stream| __v.put((__tmp_48)));
        (os).clone()
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_thread_id {
    #[offset(0)]
    thread_: u64,
}
impl std_thread_id {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut thread: u64) {
        field!(this, thread_).write(thread);
    }
}
impl Default for std_thread_id {
    fn default() -> Self {
        { std_thread_id { thread_: 0_u64 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_thread {
    #[offset(0)]
    #[byte_size(8)]
    id_: std_thread_id,
}
impl std_thread {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_thread>) {
        let other = other.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        ({
            std_thread::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, id_)).bind_lvalue(),
            (field_ptr!(other, id_)).bind_lvalue(),
        );
    }
    pub fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({ operator_eq_74(this.with(|__s| __s.id_), <std_thread_id>::default()) });
    }
    pub fn join(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_69(
                if ({ std_thread::joinable(LvalueRef::bind(this.clone())) }) {
                    libcc2rs::c_pthread_join(
                        (this.with(|__s| __s.id_.thread_)),
                        (Ptr::<AnyPtr>::null()),
                    )
                } else {
                    libc::EINVAL
                },
            )
        });
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn detach(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_69(
                if ({ std_thread::joinable(LvalueRef::bind(this.clone())) }) {
                    libcc2rs::c_pthread_detach((this.with(|__s| __s.id_.thread_)))
                } else {
                    libc::EINVAL
                },
            )
        });
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.const_cast();
        return this.with(|__s| __s.id_);
    }
    pub fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        return this.with(|__s| __s.id_.thread_);
    }
    pub fn hardware_concurrency() -> u32 {
        return ((libcc2rs::c_sysconf(((84_u32) as i32))) as u32);
    }
}
impl Destructible for std_thread {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ({ std_thread::joinable(LvalueRef::bind(this.clone())) }) {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_thread>) -> LvalueRef<std_thread> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ std_thread::joinable(LvalueRef::bind(this.clone())) }) {
            libcc2rs::terminate();
        }
        ({
            std_thread::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_thread {
    fn default() -> Self {
        {
            std_thread {
                id_: <std_thread_id>::default(),
            }
        }
    }
}
pub fn get_id_77() -> std_thread_id {
    return {
        let __v: Value<std_thread_id> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_thread_id::constructor_2(__v.as_pointer(), libcc2rs::thread_id());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub type std_cv_status = i32;
pub const std_cv_status_no_timeout: std_cv_status = 0;
pub const std_cv_status_timeout: std_cv_status = 1;
#[derive(TypeTraits, CppRecord)]
#[byte_size(48)]
pub struct std_condition_variable {
    #[offset(0)]
    #[byte_size(48)]
    cond_: PthreadCond,
}
impl std_condition_variable {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, cond_).write(Default::default());
    }
    pub fn notify_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_cond_signal((field_ptr!(this, cond_)));
    }
    pub fn notify_all(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_cond_broadcast((field_ptr!(this, cond_)));
    }
    pub fn wait(this: LvalueRef<Self>, lock: LvalueRef<std_unique_lock_std_mutex_>) {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        libcc2rs::c_pthread_cond_wait(
            (field_ptr!(this, cond_)),
            ({
                std_mutex::native_handle(LvalueRef::bind(
                    ({ std_unique_lock_std_mutex_::mutex(LvalueRef::bind((lock).clone())) }),
                ))
            }),
        );
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadCond> {
        let this = this.as_pointer();
        return (field_ptr!(this, cond_));
    }
    pub fn wait_8_class__lambda_at_std_thread_cpp_32_18_(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        predicate: FnPtr<fn() -> bool>,
    ) {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        let predicate: Value<FnPtr<fn() -> bool>> = Rc::new(RefCell::new(predicate));
        'loop_: while !({ (*predicate.borrow()).call() }) {
            ({
                std_condition_variable::wait(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((lock).clone()),
                )
            });
        }
    }
    pub fn wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_cv_status {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        let time = time.const_cast();
        let end: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(
            ({ __cpp2rust_system_time_70(LvalueRef::bind((time).clone())) }),
        ));
        libcc2rs::c_pthread_cond_timedwait(
            (field_ptr!(this, cond_)),
            ({
                std_mutex::native_handle(LvalueRef::bind(
                    ({ std_unique_lock_std_mutex_::mutex(LvalueRef::bind((lock).clone())) }),
                ))
            }),
            (end.as_pointer()),
        );
        return if {
            temporary!(__tmp_49: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            libcc2rs::is_lt(
                ({
                    temporary!(
                        __tmp_49 = Rc::new(RefCell::new(({ std_chrono_steady_clock::now() })))
                    );
                    operator_cmp_12(
                        LvalueRef::bind(__tmp_49.as_pointer()),
                        LvalueRef::bind((time).clone()),
                    )
                }),
            )
        } {
            std_cv_status_no_timeout
        } else {
            std_cv_status_timeout
        };
    }
    pub fn wait_until_10_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000____class__lambda_at_std_thread_cpp_144_28_(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
        predicate: FnPtr<fn() -> bool>,
    ) -> bool {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        let time = time.const_cast();
        let predicate: Value<FnPtr<fn() -> bool>> = Rc::new(RefCell::new(predicate));
        'loop_: while !({ (*predicate.borrow()).call() }) {
            if (({
                std_condition_variable::wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (lock ).clone() ) , LvalueRef ::bind ( (time ).clone() ) , )
            }) == std_cv_status_timeout)
            {
                return ({ (*predicate.borrow()).call() });
            }
        }
        return true;
    }
    pub fn wait_for_11_long_struct_std_ratio_1__1000_(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) -> std_cv_status {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        let time = time.const_cast();
        return {
            temporary!(__tmp_50: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_50 = Rc::new(RefCell::new(
                        ({ __cpp2rust_deadline_71(LvalueRef::bind((time).clone()),) })
                    ))
                );
                std_condition_variable::wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (lock ).clone() ) , LvalueRef ::bind ( __tmp_50.as_pointer() ) , )
            })
        };
    }
    pub fn wait_for_12_long_struct_std_ratio_1__1000__class__lambda_at_std_thread_cpp_144_28_(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
        predicate: FnPtr<fn() -> bool>,
    ) -> bool {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        let time = time.const_cast();
        let predicate: Value<FnPtr<fn() -> bool>> = Rc::new(RefCell::new(predicate));
        return {
            temporary!(__tmp_51: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_51 = Rc::new(RefCell::new(
                        ({ __cpp2rust_deadline_71(LvalueRef::bind((time).clone()),) })
                    ))
                );
                std_condition_variable::wait_until_10_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000____class__lambda_at_std_thread_cpp_144_28_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (lock ).clone() ) , LvalueRef ::bind ( __tmp_51.as_pointer() ) , { (*predicate.borrow()) .move_from()  } , )
            })
        };
    }
}
impl Destructible for std_condition_variable {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        0;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__int_ {}
impl std___cpp2rust_key_of_map_int__int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_48 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ))
        })
    }
}
pub fn __cpp2rust_tree_next_78(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((link.with(|__s| __s.right.clone())).is_null()) {
        link = link.with(|__s| __s.right.clone());
        'loop_: while !((link.with(|__s| __s.left.clone())).is_null()) {
            link = link.with(|__s| __s.left.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return if ({ link.with(|__s| __s.right.clone()) } != { (parent).clone() }) {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_79(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (link.with(|__s| __s.red))
        && (((link.with(|__s| __s.parent.clone())).is_null())
            || ({
                link.with(|__s| __s.parent.clone())
                    .with(|__s| __s.parent.clone())
            } == { (link).clone() }))
    {
        return link.with(|__s| __s.right.clone());
    }
    if !((link.with(|__s| __s.left.clone())).is_null()) {
        link = link.with(|__s| __s.left.clone());
        'loop_: while !((link.with(|__s| __s.right.clone())).is_null()) {
            link = link.with(|__s| __s.right.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_80(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = from.with(|__s| __s.parent.clone());
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((to).clone());
    } else if ({ (from).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_81(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_80((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_82(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_80((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_83(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.left.clone()) }) {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.right.clone()) }) {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { header.with(|__s| __s.parent.clone()) })
        && (link.with(|__s| __s.parent.clone()).with(|__s| __s.red))
    {
        parent = link.with(|__s| __s.parent.clone());
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.parent.clone());
        let mut parent_left: bool =
            ({ (parent).clone() } == { grandparent.with(|__s| __s.left.clone()) });
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            grandparent.with(|__s| __s.right.clone())
        } else {
            grandparent.with(|__s| __s.left.clone())
        };
        if (!((uncle).is_null())) && (uncle.with(|__s| __s.red)) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
                ({ __cpp2rust_tree_rotate_left_81((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_82((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_82((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_81((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_78(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_78(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_84(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_49 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_48 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_51 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_52: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_52 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_84 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_52.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_53: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_53 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_79 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_83 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_54: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_54, ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_54.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_40 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_42 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_43 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_58 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_53 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_55 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_> for std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > ) -> Ptr< std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>(offset_of_field!(std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___, __base))) } }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn operator_index_3(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_56: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_55: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(((*((*temporary!(__tmp_56, ( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_56.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_const_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_57: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_57 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_57.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_recursive_mutex {
    #[offset(0)]
    #[byte_size(40)]
    mutex_: PthreadMutex,
}
impl std_recursive_mutex {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, mutex_).write(Default::default());
        let attr: Value<PthreadMutexAttr> = Rc::new(RefCell::new(Default::default()));
        {
            (attr.as_pointer()).write(Default::default());
            0
        };
        libcc2rs::c_pthread_mutexattr_settype((attr.as_pointer()), ((1_u32) as i32));
        libcc2rs::c_pthread_mutex_init((field_ptr!(this, mutex_)), (attr.as_pointer()));
        0;
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_69(libcc2rs::c_pthread_mutex_lock((field_ptr!(this, mutex_))))
        });
    }
    pub fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (libcc2rs::c_pthread_mutex_trylock((field_ptr!(this, mutex_))) == 0);
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_unlock((field_ptr!(this, mutex_)));
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadMutex> {
        let this = this.as_pointer();
        return (field_ptr!(this, mutex_));
    }
}
impl Destructible for std_recursive_mutex {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_destroy((field_ptr!(this, mutex_)));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(40)]
pub struct std___cpp2rust_timed_mutex_std_mutex_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_mutex,
}
impl Upcast<std_mutex> for std___cpp2rust_timed_mutex_std_mutex_ {
    fn upcast(__p: Ptr<std___cpp2rust_timed_mutex_std_mutex_>) -> Ptr<std_mutex> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_timed_mutex_std_mutex_> for std_mutex {
    fn downcast(__p: Ptr<std_mutex>) -> Ptr<std___cpp2rust_timed_mutex_std_mutex_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_timed_mutex_std_mutex_>(offset_of_field!(
                std___cpp2rust_timed_mutex_std_mutex_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_timed_mutex_std_mutex_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_mutex::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn try_lock_for_1_long_struct_std_ratio_1__1000_(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) -> bool {
        let this = this.as_pointer();
        let time = time.const_cast();
        return {
            temporary!(__tmp_58: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_58 = Rc::new(RefCell::new(
                        ({ __cpp2rust_deadline_71(LvalueRef::bind((time).clone()),) })
                    ))
                );
                std___cpp2rust_timed_mutex_std_mutex_::try_lock_until_2_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( __tmp_58.as_pointer() ) , )
            })
        };
    }
    pub fn try_lock_until_2_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> bool {
        let this = this.as_pointer();
        let time = time.const_cast();
        let mut __do_while = true;
        'loop_: while __do_while
            || ({
                temporary!(__tmp_59: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                libcc2rs::is_lt(
                    ({
                        temporary!(
                            __tmp_59 = Rc::new(RefCell::new(({ std_chrono_steady_clock::now() })))
                        );
                        operator_cmp_12(
                            LvalueRef::bind(__tmp_59.as_pointer()),
                            LvalueRef::bind((time).clone()),
                        )
                    }),
                )
            })
        {
            __do_while = false;
            let end: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(
                ({ __cpp2rust_system_time_70(LvalueRef::bind((time).clone())) }),
            ));
            if (libcc2rs::c_pthread_mutex_clocklock(
                ({ std_mutex::native_handle(LvalueRef::bind(field_ptr!(this, __base))) }),
                libc::CLOCK_REALTIME,
                (end.as_pointer()),
            ) == 0)
            {
                return true;
            }
        }
        return false;
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_timed_mutex {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___cpp2rust_timed_mutex_std_mutex_,
}
impl Upcast<std___cpp2rust_timed_mutex_std_mutex_> for std_timed_mutex {
    fn upcast(__p: Ptr<std_timed_mutex>) -> Ptr<std___cpp2rust_timed_mutex_std_mutex_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_timed_mutex> for std___cpp2rust_timed_mutex_std_mutex_ {
    fn downcast(__p: Ptr<std___cpp2rust_timed_mutex_std_mutex_>) -> Ptr<std_timed_mutex> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_timed_mutex>(offset_of_field!(std_timed_mutex, __base))
        })
    }
}
impl Upcast<std_mutex> for std_timed_mutex {
    fn upcast(__p: Ptr<std_timed_mutex>) -> Ptr<std_mutex> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_timed_mutex> for std_mutex {
    fn downcast(__p: Ptr<std_mutex>) -> Ptr<std_timed_mutex> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_timed_mutex_std_mutex_>(offset_of_field!(
                std___cpp2rust_timed_mutex_std_mutex_,
                __base
            ))
            .derived_ptr::<std_timed_mutex>(offset_of_field!(std_timed_mutex, __base))
        })
    }
}
impl std_timed_mutex {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_timed_mutex_std_mutex_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
pub fn __cpp2rust_try_lock_85(lock: LvalueRef<std_mutex>) -> i32 {
    let lock = lock.as_pointer();
    return if ({ std_mutex::try_lock(LvalueRef::bind((lock).clone())) }) {
        -1_i32
    } else {
        0
    };
}
pub fn __cpp2rust_try_lock_86(lock: LvalueRef<std_unique_lock_std_mutex_>) -> i32 {
    let lock = lock.as_pointer();
    return if ({ std_unique_lock_std_mutex_::try_lock(LvalueRef::bind((lock).clone())) }) {
        -1_i32
    } else {
        0
    };
}
pub fn lock_87(
    l1: LvalueRef<std_unique_lock_std_mutex_>,
    l2: LvalueRef<std_unique_lock_std_mutex_>,
) {
    let l1 = l1.as_pointer();
    let l2 = l2.as_pointer();
    'loop_: while true {
        object!(
            first,
            std_unique_lock_std_unique_lock_std_mutex__::constructor_2(LvalueRef::bind(
                (l1).clone()
            ))
        );
        if (({ __cpp2rust_try_lock_86(LvalueRef::bind((l2).clone())) }) == -1_i32) {
            ({
                std_unique_lock_std_unique_lock_std_mutex__::release(LvalueRef::bind(
                    first.as_pointer(),
                ))
            });
            return;
        }
        ({
            std_unique_lock_std_unique_lock_std_mutex__::unlock(LvalueRef::bind(first.as_pointer()))
        });
        {
            libcc2rs::yield_turn();
            0
        };
    }
}
pub fn lock_88(l1: LvalueRef<std_mutex>, l2: LvalueRef<std_mutex>) {
    let l1 = l1.as_pointer();
    let l2 = l2.as_pointer();
    'loop_: while true {
        object!(
            first,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind((l1).clone()))
        );
        if (({ __cpp2rust_try_lock_85(LvalueRef::bind((l2).clone())) }) == -1_i32) {
            ({ std_unique_lock_std_mutex_::release(LvalueRef::bind(first.as_pointer())) });
            return;
        }
        ({ std_unique_lock_std_mutex_::unlock(LvalueRef::bind(first.as_pointer())) });
        {
            libcc2rs::yield_turn();
            0
        };
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_scoped_lock_std_mutex__std_mutex_ {
    #[offset(0)]
    #[byte_size(16)]
    mutexes_: std_tuple_std_mutex_ref__std_mutex_ref_,
}
impl std_scoped_lock_std_mutex__std_mutex_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mutexes_0: LvalueRef<std_mutex>,
        mutexes_1: LvalueRef<std_mutex>,
    ) {
        let mutexes_0 = mutexes_0.as_pointer();
        let mutexes_1 = mutexes_1.as_pointer();
        std_tuple_std_mutex_ref__std_mutex_ref_::constructor_2_1(
            field_ptr!(this, mutexes_),
            LvalueRef::bind((mutexes_0).clone()),
            LvalueRef::bind((mutexes_1).clone()),
        );
        ({
            lock_88(
                LvalueRef::bind((mutexes_0).clone()),
                LvalueRef::bind((mutexes_1).clone()),
            )
        });
    }
}
impl Destructible for std_scoped_lock_std_mutex__std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            temporary!(__tmp_60: Value<FnPtr<fn(LvalueRef<std_mutex >,LvalueRef<std_mutex >,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_60 = Rc::new(RefCell::new(FnPtr::<
                        fn(LvalueRef<std_mutex>, LvalueRef<std_mutex>),
                    >::new(
                        |mutexes_0: LvalueRef<std_mutex>, mutexes_1: LvalueRef<std_mutex>| {
                            {
                                let mutexes_0 = mutexes_0.as_pointer();
                                let mutexes_1 = mutexes_1.as_pointer();
                                {
                                    ({ std_mutex::unlock(LvalueRef::bind((mutexes_0).clone())) });
                                    ({ std_mutex::unlock(LvalueRef::bind((mutexes_1).clone())) })
                                };
                            }
                        }
                    )))
                );
                apply_39(
                    RvalueRef::bind(__tmp_60.as_pointer()),
                    LvalueRef::bind(field_ptr!(this, mutexes_)),
                )
            })
        };
    }
}
pub fn call_once_89(flag: LvalueRef<std_once_flag>, f: RvalueRef<FnPtr<fn()>>) {
    let flag = flag.as_pointer();
    let f = f.as_pointer();
    if ({
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
            LvalueRef::bind(field_ptr!(field_ptr!(flag, done_), __base)),
            memory_order_seq_cst_60.with(|rc| *rc.borrow()),
        )
    }) {
        return;
    }
    object!(
        lock,
        std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(flag, mutex_)))
    );
    if !({
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
            LvalueRef::bind(field_ptr!(field_ptr!(flag, done_), __base)),
            memory_order_seq_cst_60.with(|rc| *rc.borrow()),
        )
    }) {
        ({ __invoke_18(RvalueRef::bind((f).clone())) });
        ({
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::store(
                LvalueRef::bind(field_ptr!(field_ptr!(flag, done_), __base)),
                true,
                memory_order_seq_cst_60.with(|rc| *rc.borrow()),
            )
        });
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(48)]
pub struct std_once_flag {
    #[offset(0)]
    #[byte_size(40)]
    mutex_: std_mutex,
    #[offset(40)]
    #[byte_size(1)]
    done_: std_atomic_bool_,
}
impl std_once_flag {
    pub fn constructor_1(this: Ptr<Self>) {
        std_mutex::constructor_1(field_ptr!(this, mutex_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
            }
        });
        std_atomic_bool_::constructor_2(field_ptr!(this, done_), false);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2(this: Ptr<Self>, mut slots: Ptr< Ptr< Vec<i8> > > , mut mask: usize , mut position: usize , ) { field!(this, __slots_).write((slots ).clone() ); field!(this, __mask_).write(mask ); field!(this, __position_).write(position ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . __slots_ .clone()) , ( this .with(|__s| __s . __position_ ) & this .with(|__s| __s . __mask_ ) ) ) .read() ) ) ;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = this.as_pointer(); field!(this , __position_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_2(this: Ptr<Self>, mut slots: Ptr< Ptr< Vec<i8> > > , mut mask: usize , mut position: usize , ) { field!(this, __slots_).write((slots ).clone() ); field!(this, __mask_).write(mask ); field!(this, __position_).write(position ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . __slots_ .clone()) , ( this .with(|__s| __s . __position_ ) & this .with(|__s| __s . __mask_ ) ) ) .read() ) ) ;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); field!(this , __position_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_eq_90(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
pub fn operator_eq_91(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); } pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = other.const_cast(); field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); ( { __cpp2rust_copied_50 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) ;
} pub  fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, slots_).write(other.with(|__s| __s . slots_ .clone()) ); field!(this, capacity_).write(other.with(|__s| __s . capacity_ ) ); field!(this, first_).write(other.with(|__s| __s . first_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); field!(other, slots_) .write( Ptr::<Ptr< Vec<i8> >>::null() ) ;
field!(other, capacity_) .write( 0_usize ) ;
field!(other, first_) .write( 0_usize ) ;
field!(other, size_) .write( 0_usize ) ;
} pub fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) } ) ;
} pub fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) } ) ;
} pub fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . size_ ) , ) } ) ;
} pub fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . size_ ) , ) } ) ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( this .with(|__s| __s . size_ ) == 0_usize ) ;
} pub fn operator_index_37 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( i ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ) ;
} pub fn front_41 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( (( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind((( this ) ).clone()) , 0_usize , ) } ) ).as_pointer() ) ;
} pub fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let value = value.const_cast(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} pub fn push_back_46 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} pub fn pop_back ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( this .with(|__s| __s . size_ ) ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) , ) } ) ;
} pub fn pop_front ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , ( elem!(this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . first_ ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) , ) } ) ;
field!(this , first_) .with_mut(|__v| { __v. prefix_inc (); }) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); 'loop_: while ( this .with(|__s| __s . size_ ) > 0_usize ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this.clone()) , ) } ) ;
} } fn __delete ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { __cpp2rust_delete_47 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (value ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , slots_) ).bind_lvalue(), (field_ptr!(other , slots_) ).bind_lvalue()) ;
swap(((field_ptr!(this , capacity_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , capacity_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , first_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , first_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_52 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_61: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_61 = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_91 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_61.as_pointer() ) , ) } ) ) } { 'for_body: { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ;
} std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_7 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) , ( this .with(|__s| __s . first_ ) ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) , ( this .with(|__s| __s . first_ ) ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reserve_one ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ( this .with(|__s| __s . size_ ) < this .with(|__s| __s . capacity_ ) ) { ;
return ;
;
} let mut capacity : usize = if ( this .with(|__s| __s . capacity_ ) == 0_usize ) { 8_usize } else { ( this .with(|__s| __s . capacity_ ) ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : Ptr< Ptr< Vec<i8> > > = Ptr::alloc_array((0..capacity ).map(|_| Ptr::<Vec<i8>>::null()).collect::<Box<[Ptr< Vec<i8> > ]>>()) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < this .with(|__s| __s . size_ ) ) { 'for_body: { elem!(slots , i ) .write( ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( i ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ) ;
} i . prefix_inc () ;
} } this .with(|__s| __s . slots_ .clone()) .delete() ;
field!(this , slots_) .write( (slots ).clone() ) ;
field!(this , capacity_) .write( capacity ) ;
field!(this , first_) .write( 0_usize ) ;
} fn __link_back ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reserve_one ( LvalueRef::bind(this.clone()) , ) } ) ;
elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( this .with(|__s| __s . size_ ) ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .write( (value ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
} pub fn assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
let mut assigned : usize = 0_usize ;
;
;
'loop_: while ( ( assigned < this .with(|__s| __s . size_ ) ) ) && ( ! ( ( { operator_eq_90 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) ) { match ((( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind((( this ) ).clone()) , assigned , ) } ) ).as_pointer() , (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ,) { (__tmp_62, __tmp_63,) => { {__tmp_62 .write( ({ ((*__tmp_63.upgrade().deref()) ).clone() }) ) ;
} } } ;
assigned . prefix_inc () ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} 'loop_: while ( this .with(|__s| __s . size_ ) > assigned ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_back ( LvalueRef::bind(this.clone()) , ) } ) ;
} ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , { ((*last.borrow()) ).clone()  } , ) } ) ;
} fn __new_63_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<i8> >, ) -> Ptr< Vec<i8> > { let this = this.as_pointer(); let args = args.as_pointer(); return ( { __cpp2rust_new_element_45 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_63_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< Vec<i8> > { let this = this.as_pointer(); let args = args.const_cast(); return ( { __cpp2rust_new_element_46 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( this: LvalueRef<Self> , first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! ( ( { operator_eq_90 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . slots_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { if ( { __cpp2rust_replaces_allocator_57 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
} ( { __cpp2rust_copy_allocator_59 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_54 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_56 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(40)] c : std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1(field_ptr!(this, c)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
 } }); } pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::empty ( LvalueRef::bind(field_ptr!(this , c) ) , ) } ) ;
} pub fn front_11 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( (( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_41 ( LvalueRef::bind(field_ptr!(this , c) ) , ) } ) ).as_pointer() ) ;
} pub fn push_16 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(field_ptr!(this , c) ) , RvalueRef ::bind ( (value ).clone() ) , ) } ) ;
} pub fn pop ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(field_ptr!(this , c) ) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, _a0: LvalueRef<Const<std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 = _a0.const_cast(); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(field_ptr!(this, c), LvalueRef::bind(field_ptr!(_a0 , c) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
 } }); } pub  fn constructor_11(this: Ptr<Self>, _a0: RvalueRef<std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = _a0.as_pointer(); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(field_ptr!(this, c), RvalueRef::bind(field_ptr!(_a0 , c) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
 } }); } }
#[derive(TypeTraits, CppRecord)]
#[byte_size(56)]
pub struct std_shared_mutex {
    #[offset(0)]
    #[byte_size(56)]
    lock_: PthreadRwLock,
}
impl std_shared_mutex {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, lock_).write(Default::default());
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_69(libcc2rs::c_pthread_rwlock_wrlock((field_ptr!(this, lock_))))
        });
    }
    pub fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (libcc2rs::c_pthread_rwlock_trywrlock((field_ptr!(this, lock_))) == 0);
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_rwlock_unlock((field_ptr!(this, lock_)));
    }
    pub fn lock_shared(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_69(libcc2rs::c_pthread_rwlock_rdlock((field_ptr!(this, lock_))))
        });
    }
    pub fn try_lock_shared(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (libcc2rs::c_pthread_rwlock_tryrdlock((field_ptr!(this, lock_))) == 0);
    }
    pub fn unlock_shared(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_rwlock_unlock((field_ptr!(this, lock_)));
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadRwLock> {
        let this = this.as_pointer();
        return (field_ptr!(this, lock_));
    }
}
impl Destructible for std_shared_mutex {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        0;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_lock_std_shared_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_shared_mutex>,
    #[offset(8)]
    owns_: bool,
}
impl std_shared_lock_std_shared_mutex_ {
    pub fn constructor_2(this: Ptr<Self>, mutex: LvalueRef<std_shared_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        field!(this, owns_).write(false);
        ({ std_shared_lock_std_shared_mutex_::lock(LvalueRef::bind(this.clone())) });
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_shared_lock_std_shared_mutex_::check(LvalueRef::bind(this.clone())) });
        ({ std_shared_mutex::lock_shared(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        field!(this, owns_).write(true);
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.mutex_.clone())).is_null() {
            ({ __cpp2rust_check_thread_69(libc::EPERM) });
        }
        if this.with(|__s| __s.owns_) {
            ({ __cpp2rust_check_thread_69(libc::EDEADLK) });
        }
    }
}
impl Destructible for std_shared_lock_std_shared_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if this.with(|__s| __s.owns_) {
            ({
                std_shared_mutex::unlock_shared(LvalueRef::bind(
                    this.with(|__s| __s.mutex_.clone()),
                ))
            });
        }
    }
}
pub fn sleep_for_92(time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>) {
    let time = time.const_cast();
    if {
        temporary!(__tmp_64: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::is_lteq(
            ({
                temporary!(
                    __tmp_64 = Rc::new(RefCell::new(
                        ({ std_chrono_duration_long__std_ratio_1__1000__::zero() })
                    ))
                );
                operator_cmp_7(
                    LvalueRef::bind((time).clone()),
                    LvalueRef::bind(__tmp_64.as_pointer()),
                )
            }),
        )
    } {
        return;
    }
    let ns: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new(
        ({ duration_cast_1(LvalueRef::bind((time).clone())) }),
    ));
    let left: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    let __rhs = ((({
        std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(ns.as_pointer()))
    }) / 1000000000_i64) as ::libc::time_t);
    (*left.borrow_mut()).tv_sec = __rhs;
    let __rhs = (({
        std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(ns.as_pointer()))
    }) % 1000000000_i64);
    (*left.borrow_mut()).tv_nsec = __rhs;
    'loop_: while (libcc2rs::c_nanosleep((left.as_pointer()), (left.as_pointer())) != 0) {}
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(136)]
pub struct Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] q : std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , #[offset(40)] #[byte_size(40)] m : std_mutex , #[offset(80)] #[byte_size(48)] c : std_condition_variable , #[offset(128)] closed : bool , }
impl Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn push(this: LvalueRef<Self>, t: ParameterObject<Vec<i8>>) {
        let t = t.as_pointer();
        let this = this.as_pointer();
        {
            object!(
                lock,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, m)))
            );
            ({
                std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::push_16 ( LvalueRef::bind(field_ptr!(this , q) ) , RvalueRef ::bind ( (t ).clone() ) , )
            });
        }
        ({ std_condition_variable::notify_one(LvalueRef::bind(field_ptr!(this, c))) });
    }
    pub fn pop(this: LvalueRef<Self>, t: LvalueRef<Vec<i8>>) -> bool {
        let this = this.as_pointer();
        let t = t.as_pointer();
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, m)))
        );
        ({
            std_condition_variable::wait_8_class__lambda_at_std_thread_cpp_32_18_(
                LvalueRef::bind(field_ptr!(this, c)),
                LvalueRef::bind(lock.as_pointer()),
                {
                    lambda!(
                        {
                            let this_ : Value<Ptr< Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___ > > = Rc::new(RefCell::new((this ).clone())) ;
                        },
                        || -> bool {
                            return ((*this_.borrow()).with(|__s| __s.closed))
                                || (!({
                                    std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::empty ( LvalueRef::bind({ field_ptr!((*this_.borrow()) , q)  }) , )
                                }));
                        }
                    )
                },
            )
        });
        if ({
            std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::empty ( LvalueRef::bind(field_ptr!(this , q) ) , )
        }) {
            return false;
        }
        {
            t .write( (( { std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::front_11 ( LvalueRef::bind(field_ptr!(this , q) ) , ) } ) ).as_pointer().with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
        };
        ({
            std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::pop ( LvalueRef::bind(field_ptr!(this , q) ) , )
        });
        return true;
    }
    pub fn close(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            l,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, m)))
        );
        field!(this, closed).write(true);
        ({ std_condition_variable::notify_all(LvalueRef::bind(field_ptr!(this, c))) });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1(field_ptr!(this, q)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, q)));
            }
        });
        std_mutex::constructor_1(field_ptr!(this, m));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, m)));
            }
        });
        std_condition_variable::constructor_1(field_ptr!(this, c));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
            }
        });
        field!(this, closed).write(false);
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct Logger {
    #[offset(0)]
    #[byte_size(32)]
    pub name: Vec<i8>,
}
impl Logger {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>) {
        let n = n.as_pointer();
        field!(this, name).write(n.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
            }
        });
    }
}
impl Destructible for Logger {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"bye ")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*this.upgrade().deref()).name)))
                    });
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
    }
}
libcc2rs::thread_static!(
    pub static counter_93: Value<i32> = Rc::new(RefCell::new(10));
);
pub fn log_94() -> LvalueRef<Logger> {
    l_95_guard.with(|__guard| __guard.init(||  { let __static: Value<Logger >  = Rc::new(RefCell::new({ temporary!(__tmp_65: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __v: Value<Logger > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Logger::constructor_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_65 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"tl" ) ).to_c_bytes(); __bytes.push(0); __bytes} )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } )) ; libcc2rs::put_static_value(__static); let _ = l_95.with(|_| ()); }));
    return LvalueRef::bind(l_95.with(|v| v.as_pointer()));
}
libcc2rs::thread_static!(
    static l_95: Value<Logger> = {
        let __static: Value<Logger> = libcc2rs::take_static_value();
        libcc2rs::register_thread_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                l_95.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static l_95_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
);
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(80)]
pub struct Bank {
    #[offset(0)]
    #[byte_size(56)]
    pub m: std_shared_mutex,
    #[offset(56)]
    #[byte_size(24)]
    pub a: std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
}
impl Bank {
    pub fn add(this: LvalueRef<Self>, k: i32, mut v: i32) {
        let this = this.as_pointer();
        let k: Value<i32> = Rc::new(RefCell::new(k));
        object!(
            l,
            std_unique_lock_std_shared_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, m)))
        );
        {
            (( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(field_ptr!(this , a) ) , LvalueRef ::bind ( k .as_pointer() ) , ) } ) ).as_pointer().with_mut(|__v| *__v = *__v + v )
        };
    }
    pub fn get(this: LvalueRef<Self>, k: i32) -> i32 {
        let this = this.as_pointer();
        let k: Value<i32> = Rc::new(RefCell::new(k));
        object!(
            l,
            std_shared_lock_std_shared_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, m)))
        );
        return ((( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(field_ptr!(this , a) ) , LvalueRef ::bind ( k .as_pointer() ) , ) } ) ).as_pointer().read()) ;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_shared_mutex::constructor_1(field_ptr!(this, m));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, m)));
            }
        });
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1(
            field_ptr!(this, a),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct W {
    #[offset(0)]
    pub n: i32,
}
impl W {
    pub fn run(this: LvalueRef<Self>, mut k: i32, out: LvalueRef<i32>) {
        let this = this.as_pointer();
        let out = out.as_pointer();
        out.write((this.with(|__s| __s.n) * k));
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
}
libcc2rs::shared_static!(
    pub static once_96: Value<std_once_flag> = {
        let __static: Value<std_once_flag> = Rc::new(RefCell::new({
            let __v: Value<std_once_flag> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_once_flag::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                once_96.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    pub static inits_97: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Single {
    #[offset(0)]
    pub v: i32,
}
impl Single {
    pub fn get() -> LvalueRef<Single> {
        s_98_guard.init(|| {
            let __static: Value<Single> = Rc::new(RefCell::new({
                let __v: Value<Single> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Single::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            libcc2rs::put_static_value(__static);
            let _ = s_98.with(|_| ());
        });
        return LvalueRef::bind(s_98.with(|v| v.as_pointer()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(0);
        {
            temporary!(__tmp_67: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_66: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_66,
                    std_chrono_duration_long__std_ratio_1__1000__::constructor_3_2(
                        __tmp_66.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_67 = Rc::new(RefCell::new(2))))
                    )
                );
                sleep_for_92(LvalueRef::bind(__tmp_66.as_pointer()))
            })
        };
        (*inits_97.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
libcc2rs::shared_static!(
    static s_98: Value<Single> = libcc2rs::take_static_value();
);
static s_98_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        q,
        Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1()
    );
    object!(got, (CxxVector<Vec<i8>>), |got| CxxVector::construct(
        (got.clone()),
        ()
    ));
    object!(t, (std_thread), |t| {
        temporary!(__tmp_68: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_thread::constructor_2_1(
            t.clone(),
            RvalueRef::bind(temporary!(
                __tmp_68 = Rc::new(RefCell::new(lambda!(
                    {
                        let q : Ptr< Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = q .as_pointer() ;
                        let got: Ptr<CxxVector<Vec<i8>>> = got.as_pointer();
                    },
                    || {
                        let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
                        let _dtor_s = DestroyGuard::new(&s);
                        'loop_: while ({
                            Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___::pop ( LvalueRef::bind((q ).clone()) , LvalueRef ::bind ( s .as_pointer() ) , )
                        }) {
                            CxxVector::push_back(
                                ((got).clone()).bind_lvalue(),
                                (s.as_pointer()).bind_lvalue_const(),
                            );
                        }
                    }
                )))
            )),
        )
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5) {
            'for_body: {
                {
                    temporary!(__tmp_70: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_69: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_69 = Rc::new(RefCell::new({
                                let mut __s =
                                    (Ptr::<i8>::from_string_literal(b"item")).to_c_bytes();
                                __s.extend_from_slice(
                                    (&(*temporary!(
                                        __tmp_70 = Rc::new(RefCell::new(
                                            (i).format_into(&mut std::fmt::NumBuffer::new())
                                                .bytes()
                                                .map(|__b| __b as i8)
                                                .chain([0])
                                                .collect::<Vec<_>>()
                                        ))
                                    )
                                    .upgrade()
                                    .deref())),
                                );
                                __s
                            }))
                        );
                        Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___::push ( LvalueRef::bind(q .as_pointer() ) , ParameterObject::bind(__tmp_69.as_pointer()) , )
                    })
                };
            }
            i.postfix_inc();
        }
    }
    ({
        Queue_std_basic_string_char__std_char_traits_char___std_allocator_char___::close(
            LvalueRef::bind(q.as_pointer()),
        )
    });
    ({ std_thread::join(LvalueRef::bind(t.as_pointer())) });
    {
        let __begin1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*got.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*got.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let s: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*s.upgrade().deref()))))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    object!(b, Bank::constructor_1());
    object!(mut ts, (CxxVector<std_thread>), |ts| CxxVector::construct(
        (ts),
        ()
    ));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 4) {
            'for_body: {
                CxxVector::emplace_back((&mut ts ), (<RvalueRef<FnPtr<fn()> >>::bind((Rc::new(RefCell::new(lambda! ( { let b : Ptr< Bank > = b .as_pointer() ;
let i : Value<i32 > = Rc::new(RefCell::new((*i.borrow()) )) ;
} , | | { { temporary!(__tmp_71: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_71 = Rc::new(RefCell::new(FnPtr::<fn()>::new ( | | { { (*inits_97.with(Value::clone).borrow_mut()) . prefix_inc () ;
} } ) ))); call_once_89 ( LvalueRef ::bind ( once_96.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_71.as_pointer() ) , ) } ) } ;
( { Single::get ( ) } ) ;
{ let mut k : i32 = 0 ;
;
;
'loop_: while ( k < 50 ) { 'for_body: { ( { Bank::add ( LvalueRef::bind((b ).clone()) , ( k % 5 ) , { (*i.borrow())  } , ) } ) ;
} k . postfix_inc () ;
} } } ) ))).as_pointer() ),)) ;
            }
            (*i.borrow_mut()).postfix_inc();
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<std_thread>> = Rc::new(RefCell::new((ts).begin()));
        let __end1: Value<RandomAccessIterator<std_thread>> = Rc::new(RefCell::new((ts).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<std_thread> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            ({ std_thread::join(LvalueRef::bind((x).clone())) });
        }
    }
    {
        {
            {
                {
                    let mut __tmp_72 = { ({ Bank::get(LvalueRef::bind(b.as_pointer()), 3) }) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_72)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
            {
                let mut __tmp_73 = { inits_97.with(|rc| *rc.borrow()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_73)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let out: Value<i32> = Rc::new(RefCell::new(0));
    let w: Value<W> = Rc::new(RefCell::new(W { n: 7 }));
    object!(u, (std_thread), |u| {
        temporary!(__tmp_74: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<W >,i32 ,LvalueRef<i32 >,)> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_75: Value<Ptr< W > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<Ptr<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_thread::constructor_2_3(
            u.clone(),
            RvalueRef::bind(temporary!(
                __tmp_74 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                    fn(LvalueRef<W>, i32, LvalueRef<i32>),
                >::new(
                    W::run
                ))))
            )),
            RvalueRef::bind(temporary!(
                __tmp_75 = Rc::new(RefCell::new((w.as_pointer())))
            )),
            RvalueRef::bind(temporary!(__tmp_76 = Rc::new(RefCell::new(6)))),
            RvalueRef::bind(temporary!(
                __tmp_77 = Rc::new(RefCell::new(
                    ({ ref_99(LvalueRef::bind(out.as_pointer()),) })
                ))
            )),
        )
    });
    {
        let mut __tmp_78 = { ({ std_thread::joinable(LvalueRef::bind(u.as_pointer())) }) };
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_78)));
    };
    ({ std_thread::join(LvalueRef::bind(u.as_pointer())) });
    {
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(({ (*out.borrow()) })));
                libcc2rs::cout()
            },
            { ({ std_thread::joinable(LvalueRef::bind(u.as_pointer())) }) },
        ) {
            (__tmp_79, mut __tmp_80) => {
                __tmp_79.with_mut(|__v: &mut Stream| __v.put((__tmp_80)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(x, (std_thread), |x| {
        temporary!(__tmp_81: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_thread::constructor_2_4(
            x.clone(),
            RvalueRef::bind(temporary!(
                __tmp_81 = Rc::new(RefCell::new(FnPtr::<fn()>::new(|| {
                    {
                        (*counter_93.with(Value::clone).borrow_mut()).postfix_inc();
                        ({ log_94() });
                        {
                            {
                                let mut __tmp_82 = { counter_93.with(|rc| *rc.borrow()) };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_82)));
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                            }
                        };
                    }
                })))
            )),
        )
    });
    ({ std_thread::join(LvalueRef::bind(x.as_pointer())) });
    {
        {
            let mut __tmp_83 = { counter_93.with(|rc| *rc.borrow()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_83)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(a, std_mutex::constructor_1());
    object!(c, std_mutex::constructor_1());
    {
        object!(
            l,
            std_scoped_lock_std_mutex__std_mutex_::constructor_1(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(c.as_pointer())
            )
        );
        {
            {
                let mut __tmp_84 = { ({ std_mutex::try_lock(LvalueRef::bind(a.as_pointer())) }) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_84)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    object!(
        ul,
        std_unique_lock_std_mutex_::constructor_3(
            LvalueRef::bind(a.as_pointer()),
            defer_lock_72.with(|rc| *rc.borrow())
        )
    );
    object!(
        vl,
        std_unique_lock_std_mutex_::constructor_3(
            LvalueRef::bind(c.as_pointer()),
            defer_lock_72.with(|rc| *rc.borrow())
        )
    );
    ({
        lock_87(
            LvalueRef::bind(ul.as_pointer()),
            LvalueRef::bind(vl.as_pointer()),
        )
    });
    {
        match (
            {
                let mut __tmp_86 = {
                    ({ std_unique_lock_std_mutex_::owns_lock(LvalueRef::bind(ul.as_pointer())) })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_86)));
                libcc2rs::cout()
            },
            { ({ std_unique_lock_std_mutex_::owns_lock(LvalueRef::bind(vl.as_pointer())) }) },
        ) {
            (__tmp_85, mut __tmp_87) => {
                __tmp_85.with_mut(|__v: &mut Stream| __v.put((__tmp_87)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    ({ std_unique_lock_std_mutex_::unlock(LvalueRef::bind(ul.as_pointer())) });
    match ::libcc2rs::catch::<()>(&["St12system_error"], || {
        ({ std_unique_lock_std_mutex_::unlock(LvalueRef::bind(ul.as_pointer())) });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_system_error>>("St12system_error") {
                let e: Ptr<std_system_error> = (__thrown).clone();
                {
                    temporary!(__tmp_91: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        match (
                            {
                                {
                                    let mut __tmp_89 = {
                                        ({
                                            std_runtime_error::what_virtual(LvalueRef::bind(
                                                field_ptr!(e, __base),
                                            ))
                                        })
                                    };
                                    let __bytes = (__tmp_89).to_c_u8_bytes();
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                    libcc2rs::cout()
                                }
                            },
                            {
                                ({
                                    temporary!(
                                        __tmp_91,
                                        std_error_condition::constructor_3_1(
                                            __tmp_91.as_pointer(),
                                            std_errc_operation_not_permitted
                                        )
                                    );
                                    operator_eq_66(
                                        LvalueRef::bind(
                                            ({
                                                std_system_error::code(LvalueRef::bind((e).clone()))
                                            })
                                            .const_cast(),
                                        ),
                                        LvalueRef::bind(__tmp_91.as_pointer()),
                                    )
                                })
                            },
                        ) {
                            (__tmp_88, mut __tmp_90) => {
                                __tmp_88.with_mut(|__v: &mut Stream| __v.put((__tmp_90)));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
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
        temporary!(__tmp_95: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_94: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_98: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_97: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_93 = {
                        (({
                            temporary!(
                                __tmp_94,
                                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_2(
                                    __tmp_94.as_pointer(),
                                    LvalueRef::bind(temporary!(
                                        __tmp_95 = Rc::new(RefCell::new(5))
                                    ))
                                )
                            );
                            std_condition_variable::wait_for_11_long_struct_std_ratio_1__1000_(
                                LvalueRef::bind(cv.as_pointer()),
                                LvalueRef::bind(vl.as_pointer()),
                                LvalueRef::bind(__tmp_94.as_pointer()),
                            )
                        }) == std_cv_status_timeout)
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_93)));
                    libcc2rs::cout()
                },
                {
                    ({
                        temporary!(
                            __tmp_97,
                            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_2(
                                __tmp_97.as_pointer(),
                                LvalueRef::bind(temporary!(__tmp_98 = Rc::new(RefCell::new(5))))
                            )
                        );
                        std_condition_variable::wait_for_12_long_struct_std_ratio_1__1000__class__lambda_at_std_thread_cpp_144_28_ ( LvalueRef::bind(cv .as_pointer() ) , LvalueRef ::bind ( vl .as_pointer() ) , LvalueRef ::bind ( __tmp_97.as_pointer() ) , FnPtr::<fn() -> bool >::new ( | | -> bool { { return false ;
} } ) , )
                    })
                },
            ) {
                (__tmp_92, mut __tmp_96) => {
                    __tmp_92.with_mut(|__v: &mut Stream| __v.put((__tmp_96)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    let mut none: std_thread_id = <std_thread_id>::default();
    match (
        match (
            match (({ operator_shl_76(LvalueRef::bind(libcc2rs::cout()), none) }).as_pointer(),) {
                (__tmp_101,) => {
                    __tmp_101.with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    (__tmp_101).clone()
                }
            },
            { (!({ operator_eq_74(({ get_id_77() }), none) })) },
        ) {
            (__tmp_100, mut __tmp_102) => {
                __tmp_100.with_mut(|__v: &mut Stream| __v.put((__tmp_102)));
                (__tmp_100).clone()
            }
        },
    ) {
        (__tmp_99,) => {
            __tmp_99.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(r, std_recursive_mutex::constructor_1());
    ({ std_recursive_mutex::lock(LvalueRef::bind(r.as_pointer())) });
    {
        {
            let mut __tmp_103 =
                { ({ std_recursive_mutex::try_lock(LvalueRef::bind(r.as_pointer())) }) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_103)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    ({ std_recursive_mutex::unlock(LvalueRef::bind(r.as_pointer())) });
    ({ std_recursive_mutex::unlock(LvalueRef::bind(r.as_pointer())) });
    object!(tm, std_timed_mutex::constructor_1());
    {
        temporary!(__tmp_106: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_105: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_104 = {
                    ({
                        temporary!(
                            __tmp_105,
                            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_2(
                                __tmp_105.as_pointer(),
                                LvalueRef::bind(temporary!(__tmp_106 = Rc::new(RefCell::new(1))))
                            )
                        );
                        std___cpp2rust_timed_mutex_std_mutex_::try_lock_for_1_long_struct_std_ratio_1__1000_ ( LvalueRef::bind(field_ptr!(tm .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_105.as_pointer() ) , )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_104)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    ({
        std_mutex::unlock(LvalueRef::bind(field_ptr!(
            field_ptr!(tm.as_pointer(), __base),
            __base
        )))
    });
    match ::libcc2rs::catch::<()>(&["St12system_error"], || {
        {
            temporary!(__tmp_107: Value<std_thread > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_thread::join(LvalueRef::bind(temporary!(
                    __tmp_107 = Rc::new(RefCell::new(<std_thread>::default()))
                )))
            })
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_system_error>>("St12system_error") {
                let e: Ptr<std_system_error> = (__thrown).clone();
                {
                    {
                        let mut __tmp_108 = {
                            ({
                                std_error_code::value(LvalueRef::bind(
                                    ({ std_system_error::code(LvalueRef::bind((e).clone())) })
                                        .const_cast(),
                                ))
                            })
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_108)));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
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
            let mut __tmp_109 = { (({ std_thread::hardware_concurrency() }) > 0_u32) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_109)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(d, (std_thread), |d| {
        temporary!(__tmp_110: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_thread::constructor_2_5(
            d.clone(),
            RvalueRef::bind(temporary!(
                __tmp_110 = Rc::new(RefCell::new(FnPtr::<fn()>::new(|| { {} })))
            )),
        )
    });
    ({ std_thread::detach(LvalueRef::bind(d.as_pointer())) });
    0
}
pub fn ref_99(object: LvalueRef<i32>) -> Ptr<i32> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<FnPtr<fn()>>,), OrphanRuleMarker>
    for std_thread
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<FnPtr<fn()>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            std_thread::constructor_2_2(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_thread::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
libcc2rs::foreign_struct!(__pthread_cond_s);
libcc2rs::foreign_struct!(__atomic_wide_counter);
libcc2rs::foreign_struct!(anon_24);
libcc2rs::foreign_struct!(__pthread_rwlock_arch_t);
impl MoveAssignable for std_shared_lock_std_shared_mutex_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_lock_std_shared_mutex_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_mutex_ref__std_mutex_ref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_mutex_ref__std_mutex_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std_mutex_ref__std_mutex_ref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_mutex_ref__std_mutex_ref_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_mutex_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_shared_mutex_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_shared_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_unique_lock_std_mutex__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_unique_lock_std_mutex__::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = is_steady_14.with(|_| ());
    let _ = is_steady_15.with(|_| ());
    let _ = memory_order_seq_cst_60.with(|_| ());
    let _ = defer_lock_72.with(|_| ());
    let _ = once_96.with(|_| ());
    let _ = inits_97.with(|_| ());
}
