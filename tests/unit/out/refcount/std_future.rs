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
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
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
        temporary!(__tmp_3: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_3 = Rc::new(RefCell::new(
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
        temporary!(__tmp_4: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new(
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
impl std_chrono_duration_long__std_ratio_1__1__ {}
pub fn operator_add_4(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_8: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_7 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_8 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } + {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_9 = Rc::new(RefCell::new(b.read()))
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
        temporary!(__tmp_11: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_10 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_11 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } - {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_12 = Rc::new(RefCell::new(b.read()))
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
        temporary!(__tmp_13: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_13 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_14 = Rc::new(RefCell::new(b.read()))),
                ))
            }),
        ))
    };
}
pub fn operator_cmp_7(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_15: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_15 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(
                        __tmp_16,
                        std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(
                            __tmp_16.as_pointer(),
                            LvalueRef::bind((b).clone())
                        )
                    ),
                ))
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
        temporary!(__tmp_17: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_17 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(
                        __tmp_18,
                        std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_3(
                            __tmp_18.as_pointer(),
                            LvalueRef::bind((b).clone())
                        )
                    ),
                ))
            }),
        ))
    };
}
pub fn ceil_9(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new(
        ({ duration_cast_0(LvalueRef::bind((d).clone())) }),
    ));
    if libcc2rs::is_lt(
        ({
            operator_cmp_7(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind((d).clone()),
            )
        }),
    ) {
        return {
            temporary!(__tmp_19: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_19 = Rc::new(RefCell::new(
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
}
pub fn ceil_10(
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
}pub fn operator_add_11 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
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
pub fn operator_sub_12(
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
pub fn operator_cmp_13(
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
pub fn __read_clock_14(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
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
    pub static is_steady_15: Value<bool> = Rc::new(RefCell::new(false));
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
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(( { __read_clock_14 ( libc::CLOCK_REALTIME , ) } ) ))) )) ;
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
    pub static is_steady_16: Value<bool> = Rc::new(RefCell::new(true));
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
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_34 = Rc::new(RefCell::new(( { __read_clock_14 ( libc::CLOCK_MONOTONIC , ) } ) ))) )) ;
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
pub fn __cpp2rust_invoke_memfun_deref_17(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> > >,
    object: RvalueRef<
        Ptr<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>,
    >,
) {
    let f = f.as_pointer();
    let object = object.as_pointer();
    ({ (f.read()).call(LvalueRef::bind((object.read()))) });
    return;
}
pub fn __cpp2rust_invoke_memfun_deref_18(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> > >,
    object: RvalueRef<Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > >,
) {
    let f = f.as_pointer();
    let object = object.as_pointer();
    ({ (f.read()).call(LvalueRef::bind((object.read()))) });
    return;
}
pub fn __cpp2rust_invoke_memfun_deref_19(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> > >,
    object: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > >,
) {
    let f = f.as_pointer();
    let object = object.as_pointer();
    ({ (f.read()).call(LvalueRef::bind((object.read()))) });
    return;
}
pub fn __cpp2rust_invoke_memfun_deref_20(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> > >,
    object: RvalueRef<Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > >,
) {
    let f = f.as_pointer();
    let object = object.as_pointer();
    ({ (f.read()).call(LvalueRef::bind((object.read()))) });
    return;
}
pub fn __invoke_21(f: RvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ (f.read()).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_22(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> > >,
    args: RvalueRef<
        Ptr<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>,
    >,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                ({
                    __cpp2rust_invoke_memfun_deref_17(
                        RvalueRef::bind((f).clone()),
                        RvalueRef::bind((args).clone()),
                    )
                });
                return;
            }
        }
    }
}
pub fn __invoke_23(
    __return: Ptr<Vec<i8>>,
    f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32, ParameterObject<Vec<i8>>)>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<Ptr<i8>>,
) {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            temporary!(__tmp_35: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_35 = Rc::new(RefCell::new({
                        let mut __bytes = (args_2.read()).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                ({ (*f.upgrade().deref()).clone() }).call(
                    __return.clone(),
                    (args_1.read()),
                    ParameterObject::bind(__tmp_35.as_pointer()),
                )
            })
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_24(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> > >,
    args: RvalueRef<Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > >,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                ({
                    __cpp2rust_invoke_memfun_deref_18(
                        RvalueRef::bind((f).clone()),
                        RvalueRef::bind((args).clone()),
                    )
                });
                return;
            }
        }
    }
}
pub fn __invoke_25(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
pub fn __invoke_26(f: RvalueRef<FnPtr<fn() -> i32>>) -> i32 {
    let f = f.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_27(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> > >,
    args: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > >,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                ({
                    __cpp2rust_invoke_memfun_deref_19(
                        RvalueRef::bind((f).clone()),
                        RvalueRef::bind((args).clone()),
                    )
                });
                return;
            }
        }
    }
}
pub fn __invoke_28(
    f: LvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args_1.read()), (args_2.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_29(
    f: RvalueRef<std_packaged_task_int__int__int__>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        std_packaged_task_int__int__int__::operator_call(
            LvalueRef::bind((f).clone()),
            (args_1.read()),
            (args_2.read()),
        );
        return;
    }
}
pub fn __invoke_30(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
pub fn __invoke_31(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
pub fn __invoke_32(
    f: RvalueRef<FnPtr<fn(ParameterObject<std_stop_token>)>>,
    args: RvalueRef<std_stop_token>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            temporary!(__tmp_36: Value<std_stop_token > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_36,
                    std_stop_token::constructor_5(
                        __tmp_36.as_pointer(),
                        RvalueRef::bind((args).clone())
                    )
                );
                ({ (*f.upgrade().deref()).clone() })
                    .call(ParameterObject::bind(__tmp_36.as_pointer()))
            })
        };
        return;
    }
}
pub fn __invoke_33(f: RvalueRef<FnPtr<fn() -> i64>>) -> i64 {
    let f = f.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_34(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> > >,
    args: RvalueRef<Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > >,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                ({
                    __cpp2rust_invoke_memfun_deref_20(
                        RvalueRef::bind((f).clone()),
                        RvalueRef::bind((args).clone()),
                    )
                });
                return;
            }
        }
    }
}
pub fn __invoke_r_35(
    f: LvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            __invoke_28(
                LvalueRef::bind((f).clone()),
                RvalueRef::bind((args_1).clone()),
                RvalueRef::bind((args_2).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_36 {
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
    pub fn __value32(this: Ptr<Self>) -> Ptr<anon_36> {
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
        return this.with(|__s| __s.name_.clone());
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0);
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: Ptr<i8> = this.with(|__s| __s.name_.clone());
            'loop_: while (((c.read()) as i32) != 0) {
                'for_body: {
                    hash = ((({ hash } ^ { (((c.read()) as u8) as usize) }) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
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
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0);
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = this.with(|__s| __s.name_.clone());
        let mut b: Ptr<i8> = other.with(|__s| __s.name_.clone());
        'loop_: while (((a.read()) as i32) != 0)
            && ({ ((a.read()) as i32) } == { ((b.read()) as i32) })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ({ (((a.read()) as u8) as i32) } - { (((b.read()) as u8) as i32) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_0__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_> for std___cpp2rust_tuple_elements_1_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1_ {}
impl std___cpp2rust_tuple_elements_1_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_1_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ > >, ) { let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); field!(this, element).write((first.read()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub element:
        Ptr<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ > ) -> Ptr< std___cpp2rust_tuple_elements_1_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_> for std___cpp2rust_tuple_elements_1_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_, __base))) } }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { }
impl std___cpp2rust_tuple_elements_0__int__const_char_ptr_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: Ptr<i8>,
    ) {
        let first = first.as_pointer();
        std___cpp2rust_tuple_elements_1__const_char_ptr_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            (rest).clone(),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__int__const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__const_char_ptr_,
    #[offset(8)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__const_char_ptr_>
    for std___cpp2rust_tuple_elements_0__int__const_char_ptr_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__const_char_ptr_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__const_char_ptr_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__const_char_ptr_>
    for std___cpp2rust_tuple_elements_1__const_char_ptr_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__const_char_ptr_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__const_char_ptr_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__const_char_ptr_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int__const_char_ptr_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__int__const_char_ptr_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__const_char_ptr_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__const_char_ptr_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__const_char_ptr_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__const_char_ptr_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__const_char_ptr_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__const_char_ptr_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__const_char_ptr_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int__const_char_ptr_ {}
impl std___cpp2rust_tuple_elements_1__const_char_ptr_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag, first: Ptr<i8>) {
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__const_char_ptr_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i8>,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__const_char_ptr_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__const_char_ptr_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__const_char_ptr_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__const_char_ptr_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__const_char_ptr_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__const_char_ptr_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__const_char_ptr_ {}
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
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > >, ) { let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); field!(this, element).write((first.read()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { #[offset(0)] #[byte_size(1)] pub __base : std___cpp2rust_tuple_elements_1_ , #[offset(0)] #[byte_size(8)] pub element : Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , }
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ > ) -> Ptr< std___cpp2rust_tuple_elements_1_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_> for std___cpp2rust_tuple_elements_1_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_, __base))) } }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > >, ) { let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); field!(this, element).write((first.read()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { #[offset(0)] #[byte_size(1)] pub __base : std___cpp2rust_tuple_elements_1_ , #[offset(0)] #[byte_size(8)] pub element : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > , }
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ > ) -> Ptr< std___cpp2rust_tuple_elements_1_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_> for std___cpp2rust_tuple_elements_1_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_, __base))) } }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { }
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(4)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {}
impl std___cpp2rust_tuple_elements_0__std_stop_token_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<std_stop_token>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        std_stop_token::constructor_5(field_ptr!(this, element), RvalueRef::bind((first).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, element)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__std_stop_token_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(16)]
    pub element: std_stop_token,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__std_stop_token_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__std_stop_token_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_stop_token_>
    for std___cpp2rust_tuple_elements_1_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std_stop_token_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std_stop_token_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__std_stop_token_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__std_stop_token_ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_stop_token_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(_a0.with(|__s| __s.__base));
        std_stop_token::constructor_4(
            field_ptr!(this, element),
            LvalueRef::bind(field_ptr!(_a0, element)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, element)));
            }
        });
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_stop_token_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        std_stop_token::constructor_5(
            field_ptr!(this, element),
            RvalueRef::bind(field_ptr!(_a0, element)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, element)));
            }
        });
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > >, ) { let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); field!(this, element).write((first.read()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { #[offset(0)] #[byte_size(1)] pub __base : std___cpp2rust_tuple_elements_1_ , #[offset(0)] #[byte_size(8)] pub element : Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > , }
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ > ) -> Ptr< std___cpp2rust_tuple_elements_1_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_> for std___cpp2rust_tuple_elements_1_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_, __base))) } }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { }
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
pub struct std___cpp2rust_indices_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1_ {}
pub fn __cpp2rust_element_37(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_38(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >,
) -> LvalueRef<
    Ptr<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>,
> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_39(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__const_char_ptr_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_40(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__const_char_ptr_>,
) -> LvalueRef<Ptr<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}pub fn __cpp2rust_element_41 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >, ) -> LvalueRef<Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > >{
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}pub fn __cpp2rust_element_42 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >, ) -> LvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > >{
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_43(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_44(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_45(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_stop_token_>,
) -> LvalueRef<std_stop_token> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}pub fn __cpp2rust_element_46 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >, ) -> LvalueRef<Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > >{
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_47(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >>,
) -> LvalueRef<
    Const<
        Ptr<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>,
    >,
> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}pub fn __cpp2rust_element_48 ( elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >>, ) -> LvalueRef<Const<Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > >>{
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}pub fn __cpp2rust_element_49 ( elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >>, ) -> LvalueRef<Const<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > >>{
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}pub fn __cpp2rust_element_50 ( elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >>, ) -> LvalueRef<Const<Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > >>{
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
impl std_tuple_int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<i32>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_tuple_int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_,
}
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { pub  fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ > >, ) { let values = values.as_pointer(); std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { #[offset(0)] #[byte_size(8)] pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ , }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { fn __assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.const_cast(); let __rhs = ((( { __cpp2rust_element_47 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).const_cast().read()) ;
(( { __cpp2rust_element_38 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) } ) ).as_pointer() .write( __rhs ) ;
} fn __assign_moved_29_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.as_pointer(); let __rhs = ((( { __cpp2rust_element_38 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).as_pointer().read()) ;
(( { __cpp2rust_element_38 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) } ) ).as_pointer() .write( __rhs ) ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ > { let this = this.as_pointer(); let other = other.const_cast(); ( { std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::__assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ > { let this = this.as_pointer(); let other = other.as_pointer(); ( { std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::__assign_moved_29_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl std_tuple_int__const_char_ptr_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: Ptr<i8>) {
        let values_0 = values_0.as_pointer();
        std___cpp2rust_tuple_elements_0__int__const_char_ptr_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            (values_1).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_int__const_char_ptr_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__const_char_ptr_,
}
impl std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { pub  fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > >, ) { let values = values.as_pointer(); std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { #[offset(0)] #[byte_size(8)] pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ , }
impl std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { fn __assign_28_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.const_cast(); let __rhs = ((( { __cpp2rust_element_48 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).const_cast().read()) ;
(( { __cpp2rust_element_41 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) } ) ).as_pointer() .write( __rhs ) ;
} fn __assign_moved_29_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.as_pointer(); let __rhs = ((( { __cpp2rust_element_41 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).as_pointer().read()) ;
(( { __cpp2rust_element_41 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) } ) ).as_pointer() .write( __rhs ) ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ > { let this = this.as_pointer(); let other = other.const_cast(); ( { std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::__assign_28_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ > { let this = this.as_pointer(); let other = other.as_pointer(); ( { std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::__assign_moved_29_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { pub  fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > >, ) { let values = values.as_pointer(); std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { #[offset(0)] #[byte_size(8)] pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ , }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { fn __assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.const_cast(); let __rhs = ((( { __cpp2rust_element_49 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).const_cast().read()) ;
(( { __cpp2rust_element_42 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) } ) ).as_pointer() .write( __rhs ) ;
} fn __assign_moved_29_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.as_pointer(); let __rhs = ((( { __cpp2rust_element_42 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).as_pointer().read()) ;
(( { __cpp2rust_element_42 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) } ) ).as_pointer() .write( __rhs ) ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ > { let this = this.as_pointer(); let other = other.const_cast(); ( { std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::__assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ > { let this = this.as_pointer(); let other = other.as_pointer(); ( { std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::__assign_moved_29_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl std_tuple_int__int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: RvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
impl std_tuple_int__int_ {
    fn __assign_moved_29_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            let __rhs =
                (({ __cpp2rust_element_43(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer()
                    .read());
            ({ __cpp2rust_element_43(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            let __rhs = (({
                __cpp2rust_element_44(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .as_pointer()
            .read());
            ({
                __cpp2rust_element_44(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__int_>,
    ) -> LvalueRef<std_tuple_int__int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_int__int_::__assign_moved_29_int_int_0_1(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
                <std___cpp2rust_indices_0__1_>::default(),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl std_tuple_std_stop_token_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<std_stop_token>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__std_stop_token_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __elements)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_tuple_std_stop_token_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__std_stop_token_,
}
impl std_tuple_std_stop_token_ {
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_tuple_std_stop_token_>>) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tuple_elements_0__std_stop_token_::constructor_6(
            field_ptr!(this, __elements),
            LvalueRef::bind(field_ptr!(_a0, __elements)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __elements)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_std_stop_token_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_stop_token_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __elements)));
            }
        });
    }
}
impl std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { pub  fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > >, ) { let values = values.as_pointer(); std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { #[offset(0)] #[byte_size(8)] pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ , }
impl std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { fn __assign_28_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.const_cast(); let __rhs = ((( { __cpp2rust_element_50 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).const_cast().read()) ;
(( { __cpp2rust_element_46 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) } ) ).as_pointer() .write( __rhs ) ;
} fn __assign_moved_29_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.as_pointer(); let __rhs = ((( { __cpp2rust_element_46 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).as_pointer().read()) ;
(( { __cpp2rust_element_46 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) } ) ).as_pointer() .write( __rhs ) ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ > { let this = this.as_pointer(); let other = other.const_cast(); ( { std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::__assign_28_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ > { let this = this.as_pointer(); let other = other.as_pointer(); ( { std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::__assign_moved_29_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
pub fn get_51(t: LvalueRef<std_tuple_int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_37(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_52(
    t: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >,
) -> LvalueRef<
    Ptr<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>,
> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_38(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_53(t: LvalueRef<std_tuple_int__const_char_ptr_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_39(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_54(t: LvalueRef<std_tuple_int__const_char_ptr_>) -> LvalueRef<Ptr<i8>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_40(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}pub fn get_55 ( t: LvalueRef<std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >, ) -> LvalueRef<Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > >{
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_41(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}pub fn get_56 ( t: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >, ) -> LvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > >{
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_42(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_57(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_43(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_58(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_44(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_59(t: LvalueRef<std_tuple_std_stop_token_>) -> LvalueRef<std_stop_token> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_45(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}pub fn get_60 ( t: LvalueRef<std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >, ) -> LvalueRef<Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > >{
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_46(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
libcc2rs::shared_static!(
    pub static memory_order_seq_cst_61: Value<std_memory_order> =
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
    pub fn exchange(this: LvalueRef<Self>, mut value: bool, mut _a1: std_memory_order) -> bool {
        let this = this.as_pointer();
        return ::libcc2rs::atomic_exchange(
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
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_int_::constructor_2(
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
#[byte_size(4)]
pub struct std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_object_int_,
}
impl Upcast<std___cpp2rust_atomic_object_int_>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>,
    ) -> Ptr<std___cpp2rust_atomic_object_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_object_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_int_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>(
                offset_of_field!(
                    std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i32 {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load(
            ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
        );
    }
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                LvalueRef::bind(this.clone()),
                memory_order_seq_cst_61.with(|rc| *rc.borrow()),
            )
        });
    }
}
impl Default for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
                __base: <std___cpp2rust_atomic_object_int_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::constructor_2_1(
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
#[byte_size(4)]
pub struct std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
}
impl Upcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>,
    ) -> Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>(offset_of_field!(std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_int_>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>,
    ) -> Ptr<std___cpp2rust_atomic_object_int_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_object_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_int_>,
    ) -> Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>(
                offset_of_field!(
                    std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>(
                offset_of_field!(
                    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn fetch_add(this: LvalueRef<Self>, mut n: i32, mut _a1: std_memory_order) -> i32 {
        let this = this.as_pointer();
        return {
            let __p = ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
            let __a = n;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_add(__a)).0
        };
    }
    pub fn operator_post_inc_8(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_add(
                LvalueRef::bind(this.clone()),
                1,
                memory_order_seq_cst_61.with(|rc| *rc.borrow()),
            )
        });
    }
    pub fn operator_add_assign(this: LvalueRef<Self>, mut n: i32) -> i32 {
        let this = this.as_pointer();
        return {
            let __p = ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
            let __a = n;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_add(__a)).1
        };
    }
}
impl Default for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
                __base:
                    <std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>::default(
                    ),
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_atomic_object_int_ {
    #[offset(0)]
    value_: i32,
}
impl std___cpp2rust_atomic_object_int_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<i32>) {
        let value = value.as_pointer();
        field!(this, value_).write((value.read()));
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return (field_ptr!(this, value_));
    }
}
impl Default for std___cpp2rust_atomic_object_int_ {
    fn default() -> Self {
        { std___cpp2rust_atomic_object_int_ { value_: 0_i32 } }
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
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_atomic_int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
}
impl Upcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>
    for std_atomic_int_
{
    fn upcast(
        __p: Ptr<std_atomic_int_>,
    ) -> Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_atomic_int_>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>,
    ) -> Ptr<std_atomic_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_atomic_int_>(offset_of_field!(std_atomic_int_, __base))
        })
    }
}
impl Upcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>
    for std_atomic_int_
{
    fn upcast(
        __p: Ptr<std_atomic_int_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_atomic_int_>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>,
    ) -> Ptr<std_atomic_int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>(offset_of_field!(std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__, __base)).derived_ptr::<std_atomic_int_>(offset_of_field!(std_atomic_int_, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_int_> for std_atomic_int_ {
    fn upcast(__p: Ptr<std_atomic_int_>) -> Ptr<std___cpp2rust_atomic_object_int_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std_atomic_int_> for std___cpp2rust_atomic_object_int_ {
    fn downcast(__p: Ptr<std___cpp2rust_atomic_object_int_>) -> Ptr<std_atomic_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>(
                offset_of_field!(
                    std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>(
                offset_of_field!(
                    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
                    __base
                ),
            )
            .derived_ptr::<std_atomic_int_>(offset_of_field!(std_atomic_int_, __base))
        })
    }
}
impl std_atomic_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: i32) {
        let value: Value<i32> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
}
impl Default for std_atomic_int_ {
    fn default() -> Self {
        {
            std_atomic_int_ {
                __base:
                    <std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>::default(
                    ),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_logic_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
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
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_logic_error {
    fn upcast(__p: Ptr<std_logic_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_logic_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
        })
    }
}
impl Polymorphic for std_logic_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_logic_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_logic_error {
    fn delete_virtual(__p: Ptr<std_logic_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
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
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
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
                LvalueRef::bind(({ generic_category_64() }).const_cast()),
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
                category_: (({ generic_category_64() }).const_cast()),
            }
        }
    }
}
impl std_error_code {
    pub fn constructor_3_1(this: Ptr<Self>, mut e: std_future_errc) {
        this.write(({ make_error_code_65(e) }));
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
                LvalueRef::bind(({ system_category_66() }).const_cast()),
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
                category_: (({ system_category_66() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_67(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_code>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_error_category::operator_eq(
            LvalueRef::bind(
                ({ std_error_code::category(LvalueRef::bind((a).clone())) }).const_cast(),
            ),
            LvalueRef::bind(
                ({ std_error_code::category(LvalueRef::bind((b).clone())) }).const_cast(),
            ),
        )
    }) && ({ ({ std_error_code::value(LvalueRef::bind((a).clone())) }) } == {
        ({ std_error_code::value(LvalueRef::bind((b).clone())) })
    });
}
pub fn operator_eq_68(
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
            temporary!(__tmp_37: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_37 = Rc::new(RefCell::new(
                        ({
                            std_error_category::default_error_condition_virtual(
                                LvalueRef::bind(this.clone()),
                                code,
                            )
                        })
                    ))
                );
                operator_eq_68(
                    LvalueRef::bind(__tmp_37.as_pointer()),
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
                LvalueRef::bind(({ generic_category_64() }).const_cast()),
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
pub fn generic_category_64() -> LvalueRef<Const<std_error_category>> {
    let _ = category_69.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_69.with(|v| v.as_pointer()), __base));
}
pub fn system_category_66() -> LvalueRef<Const<std_error_category>> {
    let _ = category_70.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_70.with(|v| v.as_pointer()), __base));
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
            temporary!(__tmp_38: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_38,
                    ({
                        std_error_code::message(
                            LvalueRef::bind(code.as_pointer()),
                            __tmp_38.as_pointer(),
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
            temporary!(__tmp_40: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_39: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_39 = Rc::new(RefCell::new({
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
                                __tmp_40,
                                ({
                                    std_error_code::message(
                                        LvalueRef::bind(code.as_pointer()),
                                        __tmp_40.as_pointer(),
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
            temporary!(__tmp_41: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_41 = Rc::new(RefCell::new({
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
            temporary!(__tmp_42: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_42 = Rc::new(RefCell::new({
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
    static category_69: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_69.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static category_70: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_70.with(Value::clone).as_pointer(),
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std___cpp2rust_task_int__int__int__ {}
impl std_default_delete_std___cpp2rust_task_int__int__int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<std___cpp2rust_task_int__int__int_>,
    ) {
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
}
impl std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((32usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_long_ {}
impl std_default_delete_long_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i64>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i64>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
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
impl std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ { pub  fn constructor_4_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_task_int__int__int_ > , _a1: LvalueRef<std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ >, _a2: TrueType , ) { let _a1 = _a1.as_pointer(); let _a2 : Value<TrueType >  = Rc::new(RefCell::new(_a2)) ;
field!(this, pointer_).write((p ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std___cpp2rust_task_int__int__int_>,
}
impl std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_task_int__int__int_ > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_task_int__int__int_ > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std___cpp2rust_task_int__int__int__ > = Rc::new(RefCell::new(<std_default_delete_std___cpp2rust_task_int__int__int__ >::default() )) ;
;
;
std_default_delete_std___cpp2rust_task_int__int__int__ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} pub fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut p : Ptr< std___cpp2rust_task_int__int__int_ > = this .with(|__s| __s . pointer_ .clone()) ;
;
;
field!(this , pointer_) .write( other.with(|__s| __s . pointer_ .clone()) ) ;
field!(other, pointer_) .write( (p ).clone() ) ;
} }
impl Default for std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ { fn default() -> Self { { std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ { pointer_ : Ptr::<std___cpp2rust_task_int__int__int_>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Vec<i8>>,
}
impl std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(<std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() )) ;
;
;
std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} pub fn __reset ( this: LvalueRef<Self> , mut p : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); let mut old : Ptr< Vec<i8> > = this .with(|__s| __s . pointer_ .clone()) ;
;
;
field!(this , pointer_) .write( (p ).clone() ) ;
if ! ( ( old ).is_null() ) { ( { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , ) } ) ;
} } }
impl Default for std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn default() -> Self { { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pointer_ : Ptr::<Vec<i8>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_long_ptr__std_default_delete_long___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i64>,
}
impl std___unique_ptr_data_long_ptr__std_default_delete_long___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i64>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_long_> =
            Rc::new(RefCell::new(<std_default_delete_long_>::default()));
        std_default_delete_long_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i64>) {
        let this = this.as_pointer();
        let mut old: Ptr<i64> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_long_ptr__std_default_delete_long___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
}
impl Default for std___unique_ptr_data_long_ptr__std_default_delete_long___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_long_ptr__std_default_delete_long___true_ {
                pointer_: Ptr::<i64>::null(),
            }
        }
    }
}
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
impl std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ { pub  fn constructor_1_1(this: Ptr<Self>, ) { field!(this, data_).write(<std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ >::default() ); } }
impl std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ { pub  fn constructor_3_2(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_task_int__int__int_ > , ) { std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_ , }
impl std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ { pub  fn constructor_6(this: Ptr<Self>, other: RvalueRef<std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ >, ) { let other = other.as_pointer(); std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_::constructor_4_1(field_ptr!(this, data_), ( { std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_task_int__int__int_ > { let this = this.const_cast(); return this .with(|__s| __s . data_ . pointer_ .clone()) ;
} pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_task_int__int__int_ > { let this = this.as_pointer(); let mut p : Ptr< std___cpp2rust_task_int__int__int_ > = this .with(|__s| __s . data_ . pointer_ .clone()) ;
;
;
field!(field!(this , data_), pointer_) .write( Ptr::<std___cpp2rust_task_int__int__int_>::null() ) ;
return p ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ >, ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); let other = other.as_pointer(); ( { std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_::__swap ( LvalueRef::bind(field_ptr!(this , data_) ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , ) } ) ;
} }
impl Destructible for std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) { ( { std___unique_ptr_data_std___cpp2rust_task_int__int__int__ptr__std_default_delete_std___cpp2rust_task_int__int__int____true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , ) } ) ;
} field!(field!(this , data_), pointer_) .write( Ptr::<std___cpp2rust_task_int__int__int_>::null() ) ;
} }
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(field_ptr!(this, data_)),
                (p).clone(),
            )
        });
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1_1(this: Ptr<Self>, ) { field!(this, data_).write(<std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( this .with(|__s| __s . data_ . pointer_ .clone()) ) ;
} pub fn reset ( this: LvalueRef<Self> , mut p : Ptr< Vec<i8> > , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(field_ptr!(this , data_) ) , (p ).clone() , ) } ) ;
} }
impl Destructible for std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) { ( { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , ) } ) ;
} field!(field!(this , data_), pointer_) .write( Ptr::<Vec<i8>>::null() ) ;
} }
impl std_unique_ptr_long__std_default_delete_long__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_long_ptr__std_default_delete_long___true_>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_long__std_default_delete_long__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_long_ptr__std_default_delete_long___true_,
}
impl std_unique_ptr_long__std_default_delete_long__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i64> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<i64>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std___unique_ptr_data_long_ptr__std_default_delete_long___true_::__reset(
                LvalueRef::bind(field_ptr!(this, data_)),
                (p).clone(),
            )
        });
    }
}
impl Destructible for std_unique_ptr_long__std_default_delete_long__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_long_ptr__std_default_delete_long___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i64>::null());
    }
}
impl std_shared_ptr_std___cpp2rust_stop_state_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_stop_state>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_stop_state_::__new_block_40_struct_std___cpp2rust_stop_state ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_stop_state_::__share_this_44_struct_std___cpp2rust_stop_state ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_stop_state_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_stop_state>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std___cpp2rust_stop_state_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_stop_state_>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_stop_state_>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<std___cpp2rust_stop_state>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_stop_state_>,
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
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_stop_state> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_stop_state> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.pointer_.clone())).is_null());
    }
    fn __new_block_40_struct_std___cpp2rust_stop_state(
        mut p: Ptr<std___cpp2rust_stop_state>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((72usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_stop_state_  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_stop_state_::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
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
    fn __share_43_struct_std___cpp2rust_stop_state_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std___cpp2rust_stop_state>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_struct_std___cpp2rust_stop_state(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_stop_state>,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_stop_state_::__share_43_struct_std___cpp2rust_stop_state_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_stop_state_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_stop_state_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_stop_state_>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_stop_state_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_43: Value<std_shared_ptr_std___cpp2rust_stop_state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_stop_state_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_43,
                        std_shared_ptr_std___cpp2rust_stop_state_::constructor_10(
                            __tmp_43.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_stop_state_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_stop_state_>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_stop_state_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_44: Value<std_shared_ptr_std___cpp2rust_stop_state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_stop_state_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_44,
                        std_shared_ptr_std___cpp2rust_stop_state_::constructor_12(
                            __tmp_44.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_std___cpp2rust_stop_state_ {
    fn default() -> Self {
        {
            std_shared_ptr_std___cpp2rust_stop_state_ {
                pointer_: Ptr::<std___cpp2rust_stop_state>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_void__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_void_>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_void__::__new_block_40_class_std___cpp2rust_future_state_void_ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_void__::__share_this_44_class_std___cpp2rust_future_state_void_ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_future_state_void__ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_void_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std___cpp2rust_future_state_void__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<std___cpp2rust_future_state_void_>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__>,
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
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_void_> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_future_state_void_> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.pointer_.clone())).is_null());
    }
    fn __new_block_40_class_std___cpp2rust_future_state_void_(
        mut p: Ptr<std___cpp2rust_future_state_void_>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((112usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_future_state_void__  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_future_state_void__::constructor_1(__p.clone(), (p ).clone() ) ;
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
                        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_class_std___cpp2rust_future_state_void__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std___cpp2rust_future_state_void_>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std___cpp2rust_future_state_void_(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_future_state_void_>,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_void__::__share_43_class_std___cpp2rust_future_state_void__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_void__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_void__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_45: Value<std_shared_ptr_std___cpp2rust_future_state_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_void__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_45,
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_10(
                            __tmp_45.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_void__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_46: Value<std_shared_ptr_std___cpp2rust_future_state_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_void__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_46,
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(
                            __tmp_46.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_void__ {
    fn default() -> Self {
        {
            std_shared_ptr_std___cpp2rust_future_state_void__ {
                pointer_: Ptr::<std___cpp2rust_future_state_void_>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut p: Ptr<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_3_2(
        this: Ptr<Self>,
        mut p: Ptr<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_3_3(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_int_>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_future_state_int_ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_future_state_int_ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_3_4(
        this: Ptr<Self>,
        mut p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
    ) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_3_5(
        this: Ptr<Self>,
        mut p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
    ) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_future_state_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_int_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<std___cpp2rust_future_state_int_>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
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
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_future_state_int_> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.pointer_.clone())).is_null());
    }
    pub fn reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____void(
        this: LvalueRef<Self>,
        mut p: Ptr<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_47: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_47,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_1(
                            __tmp_47.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    pub fn reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____void(
        this: LvalueRef<Self>,
        mut p: Ptr<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_48: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_48,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_2(
                            __tmp_48.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    pub fn reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____void(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_49: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_49,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_4(
                            __tmp_49.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    pub fn reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____void(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_50: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_50,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_5(
                            __tmp_50.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    fn __new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___(
        mut p: Ptr<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((144usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::constructor_1(__p.clone(), (p ).clone() ) ;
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
                        let __p =
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___(
        mut p: Ptr<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((144usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::constructor_1(__p.clone(), (p ).clone() ) ;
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
                        let __p =
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __new_block_40_class_std___cpp2rust_future_state_int_(
        mut p: Ptr<std___cpp2rust_future_state_int_>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((120usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_future_state_int__  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_future_state_int__::constructor_1(__p.clone(), (p ).clone() ) ;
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
                        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____(
        mut p : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((136usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::constructor_1(__p.clone(), (p ).clone() ) ;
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
                        let __p =
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____(
        mut p : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((128usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::constructor_1(__p.clone(), (p ).clone() ) ;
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
                        let __p =
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_43_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std___cpp2rust_future_state_int_>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___(
        this: LvalueRef<Self>,
        mut p: Ptr<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
    fn __share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int___(
        this: LvalueRef<Self>,
        mut p: Ptr<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
    fn __share_this_44_class_std___cpp2rust_future_state_int_(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_future_state_int_>,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
    fn __share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
    fn __share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23____(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_51: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_51,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                            __tmp_51.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_52: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_52,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                            __tmp_52.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn default() -> Self {
        {
            std_shared_ptr_std___cpp2rust_future_state_int__ {
                pointer_: Ptr::<std___cpp2rust_future_state_int_>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_3_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , ) { field!(this, pointer_).write((p ).map_non_null(|__p| field_ptr!(__p, __base)) ); field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_block_40_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( (p ).clone() , FalseType , ) } ) ); ( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__share_this_44_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( LvalueRef::bind(this.clone()) , (p ).clone() , ) } ) ;
} }
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_3_2(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , ) { field!(this, pointer_).write((p ).map_non_null(|__p| field_ptr!(__p, __base)) ); field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_block_40_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( (p ).clone() , FalseType , ) } ) ); ( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__share_this_44_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( LvalueRef::bind(this.clone()) , (p ).clone() , ) } ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , #[offset(8)] #[byte_size(8)] block_ : Ptr< std___control_block > , }
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = other.const_cast(); field!(this, pointer_).write(other.with(|__s| __s . pointer_ .clone()) ); field!(this, block_).write(other.with(|__s| __s . block_ .clone()) ); ( { std___control_block::acquire ( this .with(|__s| __s . block_ .clone()) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, pointer_).write(other.with(|__s| __s . pointer_ .clone()) ); field!(this, block_).write(other.with(|__s| __s . block_ .clone()) ); field!(other, pointer_) .write( Ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() ) ;
field!(other, block_) .write( Ptr::<std___control_block>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , pointer_) ).bind_lvalue(), (field_ptr!(other , pointer_) ).bind_lvalue()) ;
swap((field_ptr!(this , block_) ).bind_lvalue(), (field_ptr!(other , block_) ).bind_lvalue()) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.const_cast(); return LvalueRef ::bind ( this .with(|__s| __s . pointer_ .clone()) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.const_cast(); return this .with(|__s| __s . pointer_ .clone()) ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( this .with(|__s| __s . pointer_ .clone()) ).is_null() ) ;
} pub fn reset_26_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____void ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , ) { let this = this.as_pointer(); { temporary!(__tmp_53: Value<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(temporary!(__tmp_53, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3_1(__tmp_53.as_pointer(), (p ).clone() ) )) , LvalueRef ::bind ( (this ).clone() ) , ) } ) } ;
} pub fn reset_26_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____void ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , ) { let this = this.as_pointer(); { temporary!(__tmp_54: Value<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(temporary!(__tmp_54, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3_2(__tmp_54.as_pointer(), (p ).clone() ) )) , LvalueRef ::bind ( (this ).clone() ) , ) } ) } ;
} fn __new_block_40_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( mut p : Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , _a1 : FalseType , ) -> Ptr< std___control_block > { let _a1 : Value<FalseType >  = Rc::new(RefCell::new(_a1)) ;
const _: () = assert!(true, "!is_void<U>::value"); ;
;
const _: () = assert!(( 152usize > 0_usize ) , "sizeof(U) > 0"); ;
;
match ::libcc2rs::catch::<Ptr< std___control_block > >(&["...", ], ||  { return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Ok(::libcc2rs::Flow::Return(__value)) => { return __value ;
} Err(__caught) => { { { let __p = (p ).clone(); if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
panic!("ub: non-void function does not return a value") } fn __new_block_40_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( mut p : Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , _a1 : FalseType , ) -> Ptr< std___control_block > { let _a1 : Value<FalseType >  = Rc::new(RefCell::new(_a1)) ;
const _: () = assert!(true, "!is_void<U>::value"); ;
;
const _: () = assert!(( 152usize > 0_usize ) , "sizeof(U) > 0"); ;
;
match ::libcc2rs::catch::<Ptr< std___control_block > >(&["...", ], ||  { return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Ok(::libcc2rs::Flow::Return(__value)) => { return __value ;
} Err(__caught) => { { { let __p = (p ).clone(); if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
panic!("ub: non-void function does not return a value") } fn __share_43_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____struct_std_integral_constant__Bool__false_ ( this: LvalueRef<Self> , mut _a0 : Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , _a1 : FalseType , mut _a2 : i64 , ) { let this = this.as_pointer(); let _a1 : Value<FalseType >  = Rc::new(RefCell::new(_a1)) ;
} fn __share_43_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____struct_std_integral_constant__Bool__false_ ( this: LvalueRef<Self> , mut _a0 : Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , _a1 : FalseType , mut _a2 : i64 , ) { let this = this.as_pointer(); let _a1 : Value<FalseType >  = Rc::new(RefCell::new(_a1)) ;
} fn __share_this_44_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , ) { let this = this.as_pointer(); ( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__share_43_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , ) } ) ;
} fn __share_this_44_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr___ ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , ) { let this = this.as_pointer(); ( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__share_43_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , ) } ) ;
} }
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___control_block::release ( this .with(|__s| __s . block_ .clone()) , ) } ) ;
} }
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.const_cast(); { temporary!(__tmp_55: Value<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(temporary!(__tmp_55, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_10(__tmp_55.as_pointer(), LvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , ) } ) } ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); { temporary!(__tmp_56: Value<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(temporary!(__tmp_56, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(__tmp_56.as_pointer(), RvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , ) } ) } ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pointer_ : Ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() , block_ : Ptr::<std___control_block>::null() , } } } }
impl std_shared_ptr_std___cpp2rust_future_state_long__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut p: Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
    ) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_long__::__new_block_40_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_long__::__share_this_44_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_long__ {
    pub fn constructor_3_2(
        this: Ptr<Self>,
        mut p: Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
    ) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_long__::__new_block_40_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_long__::__share_this_44_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_future_state_long__ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_long_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std___cpp2rust_future_state_long__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_long__>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_long__>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<std___cpp2rust_future_state_long_>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_long__>,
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
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_long_> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_future_state_long_> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.pointer_.clone())).is_null());
    }
    pub fn reset_26_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____void(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_57: Value<std_shared_ptr_std___cpp2rust_future_state_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_long__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_57,
                        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_3_1(
                            __tmp_57.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    pub fn reset_26_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____void(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_58: Value<std_shared_ptr_std___cpp2rust_future_state_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_long__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_58,
                        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_3_2(
                            __tmp_58.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    fn __new_block_40_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____(
        mut p : Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((152usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::constructor_1(__p.clone(), (p ).clone() ) ;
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
                        let __p =
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __new_block_40_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____(
        mut p : Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((152usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::constructor_1(__p.clone(), (p ).clone() ) ;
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
                        let __p =
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_43_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_long__::__share_43_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
    fn __share_this_44_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49____(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_long__::__share_43_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_long__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_long__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_long__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_long__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_59: Value<std_shared_ptr_std___cpp2rust_future_state_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_long__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_59,
                        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_10(
                            __tmp_59.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_long__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_long__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_long__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_60: Value<std_shared_ptr_std___cpp2rust_future_state_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_long__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_60,
                        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(
                            __tmp_60.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_long__ {
    fn default() -> Self {
        {
            std_shared_ptr_std___cpp2rust_future_state_long__ {
                pointer_: Ptr::<std___cpp2rust_future_state_long_>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_int_ref_>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_int_ref__::__new_block_40_class_std___cpp2rust_future_state_int_ref_ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_int_ref__::__share_this_44_class_std___cpp2rust_future_state_int_ref_ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_int_ref_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int_ref__>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int_ref__>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<std___cpp2rust_future_state_int_ref_>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int_ref__>,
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
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_int_ref_> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_future_state_int_ref_> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.pointer_.clone())).is_null());
    }
    fn __new_block_40_class_std___cpp2rust_future_state_int_ref_(
        mut p: Ptr<std___cpp2rust_future_state_int_ref_>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((120usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_future_state_int_ref__  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_future_state_int_ref__::constructor_1(__p.clone(), (p ).clone() ) ;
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
                        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_class_std___cpp2rust_future_state_int_ref__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std___cpp2rust_future_state_int_ref_>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std___cpp2rust_future_state_int_ref_(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_future_state_int_ref_>,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_int_ref__::__share_43_class_std___cpp2rust_future_state_int_ref__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int_ref__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int_ref__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_61: Value<std_shared_ptr_std___cpp2rust_future_state_int_ref__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int_ref__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_61,
                        std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_10(
                            __tmp_61.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int_ref__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int_ref__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_62: Value<std_shared_ptr_std___cpp2rust_future_state_int_ref__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int_ref__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_62,
                        std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_12(
                            __tmp_62.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
    fn default() -> Self {
        {
            std_shared_ptr_std___cpp2rust_future_state_int_ref__ {
                pointer_: Ptr::<std___cpp2rust_future_state_int_ref_>::null(),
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
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(__p.clone()));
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
impl Polymorphic for std___control_block {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___control_block>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            field!(block, uses).write((block.with(|__s| __s.uses) + 1_i64));
        }
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, uses).write((block.with(|__s| __s.uses) - 1_i64));
            if (block.with(|__s| __s.uses) == 0_i64) {
                ({ std___control_block::dispose_virtual(LvalueRef::bind((block).clone())) });
                ({ std___control_block::release_weak((block).clone()) });
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) + 1_i64));
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) - 1_i64));
            if (block.with(|__s| __s.weak_uses) == 0_i64) {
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
        field!(this, uses).write(_a0.with(|__s| __s.uses));
        field!(this, weak_uses).write(_a0.with(|__s| __s.weak_uses));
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
pub struct std___pointer_block_std___cpp2rust_stop_state_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_stop_state>,
}
impl std___pointer_block_std___cpp2rust_stop_state_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_stop_state_>(
            c"St15__pointer_blockISt21__cpp2rust_stop_stateE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_stop_state_>(
                offset_of_field!(std___pointer_block_std___cpp2rust_stop_state_, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_stop_state_>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_stop_state_>(
                offset_of_field!(std___pointer_block_std___cpp2rust_stop_state_, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_stop_state_>(
                offset_of_field!(std___pointer_block_std___cpp2rust_stop_state_, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std___cpp2rust_stop_state_::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std___cpp2rust_stop_state_>(
                        offset_of_field!(std___pointer_block_std___cpp2rust_stop_state_, __base),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_stop_state_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_stop_state_ {
    fn upcast(
        __p: Ptr<std___pointer_block_std___cpp2rust_stop_state_>,
    ) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_std___cpp2rust_stop_state_> for std___control_block {
    fn downcast(
        __p: Ptr<std___control_block>,
    ) -> Ptr<std___pointer_block_std___cpp2rust_stop_state_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_std___cpp2rust_stop_state_>(offset_of_field!(
                std___pointer_block_std___cpp2rust_stop_state_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_std___cpp2rust_stop_state_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___pointer_block_std___cpp2rust_stop_state_>,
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
impl std___pointer_block_std___cpp2rust_stop_state_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std___cpp2rust_stop_state_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_stop_state_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_stop_state_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_stop_state_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_stop_state>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_stop_state_::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_stop_state_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_stop_state_::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_stop_state_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_stop_state_::__VTABLE_0,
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
pub struct std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___
{
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_:
        Ptr<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>,
}
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(c"St15__pointer_blockISt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiPFiiEJiEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___
{
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<
        std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    >,
}
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiPFiiEJiEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , }
impl std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(c"St15__pointer_blockISt22__cpp2rust_async_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEESt21__cpp2rust_async_callIS6_Z4mainE3$_0JiPKcEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , }
impl std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEESt21__cpp2rust_async_callIS6_Z4mainE3$_0JiPKcEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_future_state_int__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_int_>,
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_int__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIiEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_int__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_int__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_int__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_int__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std___cpp2rust_future_state_int__::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                        offset_of_field!(
                            std___pointer_block_std___cpp2rust_future_state_int__,
                            __base
                        ),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_future_state_int__ {
    fn upcast(
        __p: Ptr<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_std___cpp2rust_future_state_int__> for std___control_block {
    fn downcast(
        __p: Ptr<std___control_block>,
    ) -> Ptr<std___pointer_block_std___cpp2rust_future_state_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                offset_of_field!(
                    std___pointer_block_std___cpp2rust_future_state_int__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___pointer_block_std___cpp2rust_future_state_int__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___pointer_block_std___cpp2rust_future_state_int__>,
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
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std___cpp2rust_future_state_int__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_int_>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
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
pub struct std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > , }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(c"St15__pointer_blockISt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > , }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_future_state_void__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_void_>,
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_void__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIvEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_void__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_void__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_void__>(
                )
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_void__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_void__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_void__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_void__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std___cpp2rust_future_state_void__::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_void__>(
                        offset_of_field!(
                            std___pointer_block_std___cpp2rust_future_state_void__,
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
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_void__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_future_state_void__ {
    fn upcast(
        __p: Ptr<std___pointer_block_std___cpp2rust_future_state_void__>,
    ) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_std___cpp2rust_future_state_void__> for std___control_block {
    fn downcast(
        __p: Ptr<std___control_block>,
    ) -> Ptr<std___pointer_block_std___cpp2rust_future_state_void__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_std___cpp2rust_future_state_void__>(
                offset_of_field!(
                    std___pointer_block_std___cpp2rust_future_state_void__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___pointer_block_std___cpp2rust_future_state_void__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___pointer_block_std___cpp2rust_future_state_void__>,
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
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std___cpp2rust_future_state_void__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_void__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_void_>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_void__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_void__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_void__::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_void__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_void__::__VTABLE_0,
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
pub struct std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > , }
impl std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(c"St15__pointer_blockISt22__cpp2rust_async_stateIlSt21__cpp2rust_async_callIlZ4mainE3$_0JEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > , }
impl std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateIlSt21__cpp2rust_async_callIlZ4mainE3$_0JEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_future_state_int_ref__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_int_ref_>,
}
impl std___pointer_block_std___cpp2rust_future_state_int_ref__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_int_ref__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIRiEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int_ref__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_int_ref__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_int_ref__>(
                )
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int_ref__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_int_ref__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int_ref__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_int_ref__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std___cpp2rust_future_state_int_ref__::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int_ref__>(
                        offset_of_field!(
                            std___pointer_block_std___cpp2rust_future_state_int_ref__,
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
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int_ref__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_future_state_int_ref__ {
    fn upcast(
        __p: Ptr<std___pointer_block_std___cpp2rust_future_state_int_ref__>,
    ) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_std___cpp2rust_future_state_int_ref__> for std___control_block {
    fn downcast(
        __p: Ptr<std___control_block>,
    ) -> Ptr<std___pointer_block_std___cpp2rust_future_state_int_ref__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int_ref__>(
                offset_of_field!(
                    std___pointer_block_std___cpp2rust_future_state_int_ref__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___pointer_block_std___cpp2rust_future_state_int_ref__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___pointer_block_std___cpp2rust_future_state_int_ref__>,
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
impl std___pointer_block_std___cpp2rust_future_state_int_ref__ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std___cpp2rust_future_state_int_ref__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int_ref__ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int_ref__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int_ref__ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_int_ref_>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int_ref__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_int_ref__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int_ref__::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_int_ref__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int_ref__::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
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
pub fn make_shared_71(__return: Ptr<std_shared_ptr_std___cpp2rust_stop_state_>) {
    let mut p: Ptr<std___cpp2rust_stop_state> = {
        let __p = Ptr::alloc(<std___cpp2rust_stop_state as ZeroInitialization>::zero_init());
        std___cpp2rust_stop_state::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_std___cpp2rust_stop_state_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_72(__return: Ptr<std_shared_ptr_std___cpp2rust_future_state_int__>) {
    let mut p: Ptr<std___cpp2rust_future_state_int_> = {
        let __p = Ptr::alloc(<std___cpp2rust_future_state_int_ as ZeroInitialization>::zero_init());
        std___cpp2rust_future_state_int_::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_3(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn make_shared_73(__return: Ptr<std_shared_ptr_std___cpp2rust_future_state_void__>) {
    let mut p: Ptr<std___cpp2rust_future_state_void_> = {
        let __p =
            Ptr::alloc(<std___cpp2rust_future_state_void_ as ZeroInitialization>::zero_init());
        std___cpp2rust_future_state_void_::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn make_shared_74(__return: Ptr<std_shared_ptr_std___cpp2rust_future_state_int_ref__>) {
    let mut p: Ptr<std___cpp2rust_future_state_int_ref_> = {
        let __p =
            Ptr::alloc(<std___cpp2rust_future_state_int_ref_ as ZeroInitialization>::zero_init());
        std___cpp2rust_future_state_int_ref_::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn operator_eq_75(
    a: LvalueRef<Const<std_shared_ptr_std___cpp2rust_stop_state_>>,
    b: LvalueRef<Const<std_shared_ptr_std___cpp2rust_stop_state_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        ({ std_shared_ptr_std___cpp2rust_stop_state_::get(LvalueRef::bind((a).clone())) })
    } == {
        ({ std_shared_ptr_std___cpp2rust_stop_state_::get(LvalueRef::bind((b).clone())) })
    });
}
pub fn operator_eq_76(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_stop_state_>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({ std_shared_ptr_std___cpp2rust_stop_state_::to_bool(LvalueRef::bind((p).clone())) });
}
pub fn operator_eq_77(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_future_state_void__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn operator_eq_78(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_future_state_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn operator_eq_79(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::to_bool ( LvalueRef::bind((p ).clone()) , )
    });
}
pub fn operator_eq_80(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_long__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_future_state_long__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn operator_eq_81(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int_ref__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_future_state_int_ref__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn __cpp2rust_check_thread_82(mut error: i32) {
    if (error != 0) {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_system_error as ZeroInitialization>::zero_init());
                std_system_error::constructor_4(
                    __p.clone(),
                    error,
                    LvalueRef::bind(({ generic_category_64() }).const_cast()),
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
pub fn __cpp2rust_system_time_83(
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::Timespec {
    let time = time.const_cast();
    let left: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        temporary!(__tmp_64: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_63 = Rc::new(RefCell::new(
                    ({
                        temporary!(
                            __tmp_64 = Rc::new(RefCell::new(({ std_chrono_steady_clock::now() })))
                        );
                        operator_sub_12(
                            LvalueRef::bind((time).clone()),
                            LvalueRef::bind(__tmp_64.as_pointer()),
                        )
                    })
                ))
            );
            duration_cast_3(LvalueRef::bind(__tmp_63.as_pointer()))
        })
    }));
    let ns: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        temporary!(__tmp_66: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_65 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_66 = Rc::new(RefCell::new(( { std_chrono_system_clock::now ( ) } ) )))) , )
                    })
                ))
            );
            duration_cast_3(LvalueRef::bind(__tmp_65.as_pointer()))
        })
    }));
    if {
        temporary!(__tmp_67: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::is_gt(
            ({
                temporary!(
                    __tmp_67 = Rc::new(RefCell::new(
                        ({ std_chrono_duration_long__std_ratio_1__1000000000__::zero() })
                    ))
                );
                operator_cmp_6(
                    LvalueRef::bind(left.as_pointer()),
                    LvalueRef::bind(__tmp_67.as_pointer()),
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
}pub fn __cpp2rust_deadline_84 ( time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let time = time.const_cast();
    return {
        temporary!(__tmp_68: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_68 = Rc::new(RefCell::new(({ std_chrono_steady_clock::now() }))));
            temporary!(
                __tmp_69 = Rc::new(RefCell::new(({ ceil_9(LvalueRef::bind((time).clone()),) })))
            );
            operator_add_11(
                LvalueRef::bind(__tmp_68.as_pointer()),
                LvalueRef::bind(__tmp_69.as_pointer()),
            )
        })
    };
}pub fn __cpp2rust_deadline_85 ( time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let time = time.const_cast();
    return {
        temporary!(__tmp_70: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_70 = Rc::new(RefCell::new(({ std_chrono_steady_clock::now() }))));
            temporary!(
                __tmp_71 = Rc::new(RefCell::new(
                    ({ ceil_10(LvalueRef::bind((time).clone()),) })
                ))
            );
            operator_add_11(
                LvalueRef::bind(__tmp_70.as_pointer()),
                LvalueRef::bind(__tmp_71.as_pointer()),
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
            __cpp2rust_check_thread_82(libcc2rs::c_pthread_mutex_lock((field_ptr!(this, mutex_))))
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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_thread_exit_action {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_thread_exit_action_VTable>,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_thread_exit_action>,
}
pub struct std___cpp2rust_thread_exit_action_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_thread_exit_action>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_thread_exit_action>),
    pub __destroy: fn(Ptr<std___cpp2rust_thread_exit_action>),
    pub run: fn(LvalueRef<std___cpp2rust_thread_exit_action>),
}
impl std___cpp2rust_thread_exit_action {
    const __VTABLE_0: std___cpp2rust_thread_exit_action_VTable =
        std___cpp2rust_thread_exit_action_VTable {
            __type: TypeInfo::of::<std___cpp2rust_thread_exit_action>(
                c"St29__cpp2rust_thread_exit_action",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_exit_action>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            run: |__this| pure_virtual_call(),
        };
    pub fn run_virtual(this: LvalueRef<std___cpp2rust_thread_exit_action>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_thread_exit_action {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_thread_exit_action>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_thread_exit_action {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_exit_action>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_action {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_exit_action>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_action {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_exit_action>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_exit_action::__VTABLE_0));
        field!(this, next).write(_a0.with(|__s| __s.next.clone()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_exit_action::__VTABLE_0));
        field!(this, next).write(Ptr::<std___cpp2rust_thread_exit_action>::null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(32)]
pub struct std___cpp2rust_thread_exit_call__lambda_at_future_383_31__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_thread_exit_action,
    #[offset(16)]
    #[byte_size(16)]
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_383_31__ {
    const __VTABLE_0: std___cpp2rust_thread_exit_action_VTable = std___cpp2rust_thread_exit_action_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>(c"St27__cpp2rust_thread_exit_callIZNSt18__cpp2rust_promiseIvE21finish_at_thread_exitEvEUlvE_E"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>(offset_of_field!(std___cpp2rust_thread_exit_call__lambda_at_future_383_31__, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_exit_action>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>(offset_of_field!(std___cpp2rust_thread_exit_call__lambda_at_future_383_31__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>(offset_of_field!(std___cpp2rust_thread_exit_call__lambda_at_future_383_31__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, |  { std___cpp2rust_thread_exit_call__lambda_at_future_383_31__::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>(offset_of_field!(std___cpp2rust_thread_exit_call__lambda_at_future_383_31__, __base))), ) },};
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>,
    ) {
        std___cpp2rust_thread_exit_action::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_exit_action>
    for std___cpp2rust_thread_exit_call__lambda_at_future_383_31__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>,
    ) -> Ptr<std___cpp2rust_thread_exit_action> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>
    for std___cpp2rust_thread_exit_action
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_exit_action>,
    ) -> Ptr<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>(
                offset_of_field!(
                    std___cpp2rust_thread_exit_call__lambda_at_future_383_31__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_thread_exit_call__lambda_at_future_383_31__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>,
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
impl std___cpp2rust_thread_exit_call__lambda_at_future_383_31__ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_383_31__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_383_31__ {
    pub fn constructor_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_exit_action::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_exit_call__lambda_at_future_383_31__::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ ({ ((*this.upgrade().deref()).f_).clone() }).call() });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_exit_action::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_exit_call__lambda_at_future_383_31__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_exit_action::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_exit_call__lambda_at_future_383_31__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_thread_exit_actions {
    #[offset(0)]
    #[byte_size(8)]
    pub first: Ptr<std___cpp2rust_thread_exit_action>,
}
impl std___cpp2rust_thread_exit_actions {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for std___cpp2rust_thread_exit_actions {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        'loop_: while !((this.with(|__s| __s.first.clone())).is_null()) {
            let mut action: Ptr<std___cpp2rust_thread_exit_action> =
                this.with(|__s| __s.first.clone());
            field!(this, first).write(action.with(|__s| __s.next.clone()));
            ({ std___cpp2rust_thread_exit_action::run_virtual(LvalueRef::bind((action).clone())) });
            {
                let __p = (action).clone();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
        }
    }
}
impl Default for std___cpp2rust_thread_exit_actions {
    fn default() -> Self {
        {
            std___cpp2rust_thread_exit_actions {
                first: Ptr::<std___cpp2rust_thread_exit_action>::null(),
            }
        }
    }
}
pub fn __cpp2rust_at_thread_exit_86(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    let _ = actions_87.with(|_| ());
    let mut action : Ptr< std___cpp2rust_thread_exit_action > = ({ let __p = Ptr::alloc(<std___cpp2rust_thread_exit_call__lambda_at_future_383_31__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_exit_call__lambda_at_future_383_31__::constructor_1(__p.clone(), RvalueRef::bind(f .as_pointer() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    field!(action, next).write({ (*actions_87.with(Value::clone).borrow()).first.clone() });
    (*actions_87.with(Value::clone).borrow_mut()).first = (action).clone();
}
libcc2rs::thread_static!(
    static actions_87: Value<std___cpp2rust_thread_exit_actions> = {
        let __static: Value<std___cpp2rust_thread_exit_actions> =
            Rc::new(RefCell::new(<std___cpp2rust_thread_exit_actions>::default()));
        libcc2rs::register_thread_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                actions_87.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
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
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_unique_lock_std_mutex_::check(LvalueRef::bind(this.clone())) });
        ({ std_mutex::lock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        field!(this, owns_).write(true);
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std_mutex> {
        let this = this.as_pointer();
        let mut mutex: Ptr<std_mutex> = this.with(|__s| __s.mutex_.clone());
        field!(this, mutex_).write(Ptr::<std_mutex>::null());
        field!(this, owns_).write(false);
        return mutex;
    }
    pub fn mutex(this: LvalueRef<Const<Self>>) -> Ptr<std_mutex> {
        let this = this.const_cast();
        return this.with(|__s| __s.mutex_.clone());
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.mutex_.clone())).is_null() {
            ({ __cpp2rust_check_thread_82(libc::EPERM) });
        }
        if this.with(|__s| __s.owns_) {
            ({ __cpp2rust_check_thread_82(libc::EDEADLK) });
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
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { pub  fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> > >, values: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ > >, ) { let f = f.as_pointer(); let values = values.as_pointer(); std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::__VTABLE_0)); field!(this, f_).write((f.read()) ); std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::constructor_3_1(field_ptr!(this, args_), RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_thread_main , #[offset(8)] #[byte_size(16)] f_ : MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> > , #[offset(24)] #[byte_size(8)] args_ : std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiPFiiEJiEEEFvvEJPS5_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_, __base)); __p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, |  { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_, __base))), ) },}; pub  fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_thread_main> for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ > ) -> Ptr< std___cpp2rust_thread_main >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_> for std___cpp2rust_thread_main {  fn downcast(__p: Ptr< std___cpp2rust_thread_main > ) -> Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_, __base))) } }
impl Polymorphic for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ { pub fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::call_3_0 ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::__VTABLE_0)); field!(this, f_).write(_a0.with(|__s| __s . f_ .clone()) ); field!(this, args_).write(_a0.with(|__s| __s . args_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::__VTABLE_0)); field!(this, f_).write({ (*_a0.upgrade().deref()) . f_ .clone() } ); field!(this, args_).write({ (*_a0.upgrade().deref()) . args_ .clone() } ); } fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); ( { __invoke_22 ( RvalueRef ::bind ( field_ptr!(this , f_) ) , RvalueRef ::bind ( (( { get_52 ( LvalueRef ::bind ( field_ptr!(this , args_) ) , ) } ) ).as_pointer() ) , ) } ) ;
} }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { pub  fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> > >, values: RvalueRef<Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > >, ) { let f = f.as_pointer(); let values = values.as_pointer(); std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::__VTABLE_0)); field!(this, f_).write((f.read()) ); std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::constructor_3_1(field_ptr!(this, args_), RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_thread_main , #[offset(8)] #[byte_size(16)] f_ : MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> > , #[offset(24)] #[byte_size(8)] args_ : std_tuple_std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEESt21__cpp2rust_async_callIS6_Z4mainE3$_0JiPKcEEEFvvEJPSC_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_, __base)); __p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, |  { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_, __base))), ) },}; pub  fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_thread_main> for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ > ) -> Ptr< std___cpp2rust_thread_main >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_> for std___cpp2rust_thread_main {  fn downcast(__p: Ptr< std___cpp2rust_thread_main > ) -> Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_, __base))) } }
impl Polymorphic for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ { pub fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::call_3_0 ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::__VTABLE_0)); field!(this, f_).write(_a0.with(|__s| __s . f_ .clone()) ); field!(this, args_).write(_a0.with(|__s| __s . args_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::__VTABLE_0)); field!(this, f_).write({ (*_a0.upgrade().deref()) . f_ .clone() } ); field!(this, args_).write({ (*_a0.upgrade().deref()) . args_ .clone() } ); } fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); ( { __invoke_24 ( RvalueRef ::bind ( field_ptr!(this , f_) ) , RvalueRef ::bind ( (( { get_55 ( LvalueRef ::bind ( field_ptr!(this , args_) ) , ) } ) ).as_pointer() ) , ) } ) ;
} }
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__::__VTABLE_0,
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
#[byte_size(24)]
pub struct std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn()>,
    #[offset(16)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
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
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
                        __base
                    ),
                );
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__::run(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>(
                        offset_of_field!(
                            std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
                            __base
                        ),
                    ),
            ))
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>(
                offset_of_field!(
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>,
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
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(_a0.with(|__s| __s.args_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        ({ __invoke_25(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { pub  fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> > >, values: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > >, ) { let f = f.as_pointer(); let values = values.as_pointer(); std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::__VTABLE_0)); field!(this, f_).write((f.read()) ); std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::constructor_3_1(field_ptr!(this, args_), RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_thread_main , #[offset(8)] #[byte_size(16)] f_ : MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> > , #[offset(24)] #[byte_size(8)] args_ : std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEFvvEJPS4_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_, __base)); __p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, |  { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_, __base))), ) },}; pub  fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_thread_main> for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ > ) -> Ptr< std___cpp2rust_thread_main >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_> for std___cpp2rust_thread_main {  fn downcast(__p: Ptr< std___cpp2rust_thread_main > ) -> Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_, __base))) } }
impl Polymorphic for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ { pub fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::call_3_0 ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::__VTABLE_0)); field!(this, f_).write(_a0.with(|__s| __s . f_ .clone()) ); field!(this, args_).write(_a0.with(|__s| __s . args_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::__VTABLE_0)); field!(this, f_).write({ (*_a0.upgrade().deref()) . f_ .clone() } ); field!(this, args_).write({ (*_a0.upgrade().deref()) . args_ .clone() } ); } fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); ( { __invoke_27 ( RvalueRef ::bind ( field_ptr!(this , f_) ) , RvalueRef ::bind ( (( { get_56 ( LvalueRef ::bind ( field_ptr!(this , args_) ) , ) } ) ).as_pointer() ) , ) } ) ;
} }
impl std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        f: RvalueRef<std_packaged_task_int__int__int__>,
        values_1: RvalueRef<i32>,
        values_2: RvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_::__VTABLE_0,
        ));
        std_packaged_task_int__int__int__::constructor_4(
            field_ptr!(this, f_),
            RvalueRef::bind((f).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
        std_tuple_int__int_::constructor_3_1(
            field_ptr!(this, args_),
            RvalueRef::bind((values_1).clone()),
            RvalueRef::bind((values_2).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(24)]
    f_: std_packaged_task_int__int__int__,
    #[offset(32)]
    #[byte_size(8)]
    args_: std_tuple_int__int_,
}
impl std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_,
        >(c"St22__cpp2rust_thread_callISt13packaged_taskIFiiiEEJiiEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>(offset_of_field!(std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_,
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
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>(offset_of_field!(std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>(offset_of_field!(std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>(offset_of_field!(std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_, __base))), )
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>(offset_of_field!(std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_, __base)))
    }
}
impl Polymorphic for std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>,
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
impl std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_::call_3_0_1(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices_0__1_>::default(),
            )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_::__VTABLE_0,
        ));
        std_packaged_task_int__int__int__::constructor_4(
            field_ptr!(this, f_),
            RvalueRef::bind(field_ptr!(_a0, f_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3_0_1(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0__1_) {
        let this = this.as_pointer();
        ({
            __invoke_29(
                RvalueRef::bind(field_ptr!(this, f_)),
                RvalueRef::bind(
                    ({ get_57(LvalueRef::bind(field_ptr!(this, args_))) }).as_pointer(),
                ),
                RvalueRef::bind(
                    ({ get_58(LvalueRef::bind(field_ptr!(this, args_))) }).as_pointer(),
                ),
            )
        });
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(48)]
pub struct std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(32)]
    f_: FnPtr<fn()>,
    #[offset(40)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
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
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__::run(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>(
                        offset_of_field!(
                            std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
                            __base
                        ),
                    ),
            ))
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>(
                offset_of_field!(
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>,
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
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
        field!(this, args_).write(_a0.with(|__s| __s.args_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        ({ __invoke_30(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__::__VTABLE_0,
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
#[byte_size(24)]
pub struct std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn()>,
    #[offset(16)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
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
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
                        __base
                    ),
                );
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__::run(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>(
                        offset_of_field!(
                            std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
                            __base
                        ),
                    ),
            ))
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>(
                offset_of_field!(
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>,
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
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(_a0.with(|__s| __s.args_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        ({ __invoke_31(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        f: RvalueRef<FnPtr<fn(ParameterObject<std_stop_token>)>>,
        values: RvalueRef<std_stop_token>,
    ) {
        let f = f.as_pointer();
        let values = values.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        std_tuple_std_stop_token_::constructor_3_1(
            field_ptr!(this, args_),
            RvalueRef::bind((values).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, args_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(32)]
pub struct std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn(ParameterObject<std_stop_token>)>,
    #[offset(16)]
    #[byte_size(16)]
    args_: std_tuple_std_stop_token_,
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JSt10stop_tokenEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_,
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
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_, __base))), )
        },
    };
    pub fn run_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_,
        >,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_, __base)))
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_>,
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
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_::call_3_0(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices_0_>::default(),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        std_tuple_std_stop_token_::constructor_4(
            field_ptr!(this, args_),
            LvalueRef::bind(field_ptr!(_a0, args_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, args_)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        std_tuple_std_stop_token_::constructor_5(
            field_ptr!(this, args_),
            RvalueRef::bind(field_ptr!(_a0, args_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, args_)));
            }
        });
    }
    fn call_3_0(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0_) {
        let this = this.as_pointer();
        ({
            __invoke_32(
                RvalueRef::bind(field_ptr!(this, f_)),
                RvalueRef::bind(
                    ({ get_59(LvalueRef::bind(field_ptr!(this, args_))) }).as_pointer(),
                ),
            )
        });
    }
}
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { pub  fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> > >, values: RvalueRef<Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > >, ) { let f = f.as_pointer(); let values = values.as_pointer(); std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::__VTABLE_0)); field!(this, f_).write((f.read()) ); std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::constructor_3_1(field_ptr!(this, args_), RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_thread_main , #[offset(8)] #[byte_size(16)] f_ : MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> > , #[offset(24)] #[byte_size(8)] args_ : std_tuple_std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateIlSt21__cpp2rust_async_callIlZ4mainE3$_0JEEEFvvEJPS4_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_, __base)); __p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, |  { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_, __base))), ) },}; pub  fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_thread_main> for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ > ) -> Ptr< std___cpp2rust_thread_main >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_> for std___cpp2rust_thread_main {  fn downcast(__p: Ptr< std___cpp2rust_thread_main > ) -> Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_, __base))) } }
impl Polymorphic for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ { pub fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::call_3_0 ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::__VTABLE_0)); field!(this, f_).write(_a0.with(|__s| __s . f_ .clone()) ); field!(this, args_).write(_a0.with(|__s| __s . args_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::__VTABLE_0)); field!(this, f_).write({ (*_a0.upgrade().deref()) . f_ .clone() } ); field!(this, args_).write({ (*_a0.upgrade().deref()) . args_ .clone() } ); } fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); ( { __invoke_34 ( RvalueRef ::bind ( field_ptr!(this , f_) ) , RvalueRef ::bind ( (( { get_60 ( LvalueRef ::bind ( field_ptr!(this , args_) ) , ) } ) ).as_pointer() ) , ) } ) ;
} }
pub fn __cpp2rust_run_thread_88(mut main: AnyPtr) -> AnyPtr {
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
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_std_future_cpp_27_17__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_82 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_88) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        f: RvalueRef<std_packaged_task_int__int__int__>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call_std_packaged_task_int__int__int____int__int_::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() ), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_82 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_88) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> > >,
        args: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ > >,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int___ptr_::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_82 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_88) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_4(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> > >,
        args: RvalueRef<Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > >,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_____std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr___ptr_::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_82 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_88) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_5(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> > >,
        args: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > >,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23____ptr_::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_82 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_88) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_6(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_std_future_cpp_58_21__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_82 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_88) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_7(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_std_future_cpp_72_22__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_82 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_88) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_8(
        this: Ptr<Self>,
        f: RvalueRef<FnPtr<fn(ParameterObject<std_stop_token>)>>,
        args: RvalueRef<std_stop_token>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_std_future_cpp_86_20___std_stop_token_::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_82 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_88) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_9(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> > >,
        args: RvalueRef<Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > >,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_____std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49____ptr_::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_82 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_88) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
pub fn operator_eq_89(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_ == b.thread_);
}
pub fn operator_cmp_90(mut a: std_thread_id, mut b: std_thread_id) -> libcc2rs::StrongOrdering {
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.thread_), &(b.thread_)));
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
        return !({ operator_eq_89(this.with(|__s| __s.id_), <std_thread_id>::default()) });
    }
    pub fn join(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_82(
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
            __cpp2rust_check_thread_82(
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
pub fn get_id_91() -> std_thread_id {
    return {
        let __v: Value<std_thread_id> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_thread_id::constructor_2(__v.as_pointer(), libcc2rs::thread_id());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn yield_92() {
    {
        libcc2rs::yield_turn();
        0
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_nostopstate_t {}
libcc2rs::shared_static!(
    pub static nostopstate_93: Value<std_nostopstate_t> =
        Rc::new(RefCell::new(<std_nostopstate_t>::default()));
);
#[derive(
    TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable,
)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_stop_callback {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_stop_callback_VTable>,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_stop_callback>,
    #[offset(16)]
    #[byte_size(8)]
    pub previous: Ptr<std___cpp2rust_stop_callback>,
    #[offset(24)]
    pub registered: bool,
}
pub struct std___cpp2rust_stop_callback_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_stop_callback>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub run: fn(LvalueRef<std___cpp2rust_stop_callback>),
}
impl std___cpp2rust_stop_callback {
    const __VTABLE_0: std___cpp2rust_stop_callback_VTable = std___cpp2rust_stop_callback_VTable {
        __type: TypeInfo::of::<std___cpp2rust_stop_callback>(c"St24__cpp2rust_stop_callback"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_stop_callback>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        run: |__this| pure_virtual_call(),
    };
    pub fn run_virtual(this: LvalueRef<std___cpp2rust_stop_callback>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_stop_callback {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_stop_callback>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_stop_callback {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_stop_callback::__VTABLE_0));
        field!(this, next).write(Ptr::<std___cpp2rust_stop_callback>::null());
        field!(this, previous).write(Ptr::<std___cpp2rust_stop_callback>::null());
        field!(this, registered).write(false);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_stop_callback>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_stop_callback::__VTABLE_0));
        field!(this, next).write(_a0.with(|__s| __s.next.clone()));
        field!(this, previous).write(_a0.with(|__s| __s.previous.clone()));
        field!(this, registered).write(_a0.with(|__s| __s.registered));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(72)]
pub struct std___cpp2rust_stop_state {
    #[offset(0)]
    #[byte_size(40)]
    pub mutex_: std_mutex,
    #[offset(40)]
    pub requested: bool,
    #[offset(44)]
    pub sources: i32,
    #[offset(48)]
    #[byte_size(8)]
    pub requester: std_thread_id,
    #[offset(56)]
    #[byte_size(8)]
    pub first: Ptr<std___cpp2rust_stop_callback>,
    #[offset(64)]
    #[byte_size(8)]
    pub running: Ptr<std___cpp2rust_stop_callback>,
}
impl std___cpp2rust_stop_state {
    pub fn request(this: LvalueRef<Self>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({ std_mutex::lock(LvalueRef::bind(field_ptr!(this, mutex_))) });
        if this.with(|__s| __s.requested) {
            ({ std_mutex::unlock(LvalueRef::bind(field_ptr!(this, mutex_))) });
            return false;
        }
        field!(this, requested).write(true);
        let __rhs = ({ get_id_91() });
        field!(this, requester).write(__rhs);
        'loop_: while !((this.with(|__s| __s.first.clone())).is_null()) {
            let mut callback: Ptr<std___cpp2rust_stop_callback> =
                this.with(|__s| __s.first.clone());
            ({
                std___cpp2rust_stop_state::remove(LvalueRef::bind(this.clone()), (callback).clone())
            });
            field!(this, running).write((callback).clone());
            ({ std_mutex::unlock(LvalueRef::bind(field_ptr!(this, mutex_))) });
            ({ std___cpp2rust_stop_callback::run_virtual(LvalueRef::bind((callback).clone())) });
            ({ std_mutex::lock(LvalueRef::bind(field_ptr!(this, mutex_))) });
            field!(this, running).write(Ptr::<std___cpp2rust_stop_callback>::null());
        }
        ({ std_mutex::unlock(LvalueRef::bind(field_ptr!(this, mutex_))) });
        return true;
    }
    pub fn add(this: LvalueRef<Self>, mut callback: Ptr<std___cpp2rust_stop_callback>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if this.with(|__s| __s.requested) {
            return true;
        }
        if (this.with(|__s| __s.sources) == 0) {
            return false;
        }
        field!(callback, next).write(this.with(|__s| __s.first.clone()));
        if !((this.with(|__s| __s.first.clone())).is_null()) {
            field!(this.with(|__s| __s.first.clone()), previous).write((callback).clone());
        }
        field!(this, first).write((callback).clone());
        field!(callback, registered).write(true);
        return false;
    }
    pub fn erase(this: LvalueRef<Self>, mut callback: Ptr<std___cpp2rust_stop_callback>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({ std_mutex::lock(LvalueRef::bind(field_ptr!(this, mutex_))) });
        if callback.with(|__s| __s.registered) {
            ({
                std___cpp2rust_stop_state::remove(LvalueRef::bind(this.clone()), (callback).clone())
            });
        }
        'loop_: while ({ this.with(|__s| __s.running.clone()) } == { (callback).clone() })
            && (!({ operator_eq_89(this.with(|__s| __s.requester), ({ get_id_91() })) }))
        {
            ({ std_mutex::unlock(LvalueRef::bind(field_ptr!(this, mutex_))) });
            ({ yield_92() });
            ({ std_mutex::lock(LvalueRef::bind(field_ptr!(this, mutex_))) });
        }
        ({ std_mutex::unlock(LvalueRef::bind(field_ptr!(this, mutex_))) });
    }
    pub fn remove(this: LvalueRef<Self>, mut callback: Ptr<std___cpp2rust_stop_callback>) {
        let this = this.as_pointer();
        if !((callback.with(|__s| __s.previous.clone())).is_null()) {
            field!(callback.with(|__s| __s.previous.clone()), next)
                .write(callback.with(|__s| __s.next.clone()));
        } else {
            field!(this, first).write(callback.with(|__s| __s.next.clone()));
        }
        if !((callback.with(|__s| __s.next.clone())).is_null()) {
            field!(callback.with(|__s| __s.next.clone()), previous)
                .write(callback.with(|__s| __s.previous.clone()));
        }
        field!(callback, next).write(Ptr::<std___cpp2rust_stop_callback>::null());
        field!(callback, previous).write(Ptr::<std___cpp2rust_stop_callback>::null());
        field!(callback, registered).write(false);
    }
    pub fn is_requested(this: LvalueRef<Self>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        return this.with(|__s| __s.requested);
    }
    pub fn is_possible(this: LvalueRef<Self>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        return (this.with(|__s| __s.requested)) || (this.with(|__s| __s.sources) > 0);
    }
    pub fn add_source(this: LvalueRef<Self>, mut n: i32) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        {
            field!(this, sources).with_mut(|__v| *__v = *__v + n)
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_mutex::constructor_1(field_ptr!(this, mutex_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
            }
        });
        field!(this, requested).write(false);
        field!(this, sources).write(0);
        field!(this, requester).write(<std_thread_id>::default());
        field!(this, first).write(Ptr::<std___cpp2rust_stop_callback>::null());
        field!(this, running).write(Ptr::<std___cpp2rust_stop_callback>::null());
    }
}
impl std_stop_callback__lambda_at_std_future_cpp_87_33__ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        token: LvalueRef<Const<std_stop_token>>,
        callback: RvalueRef<FnPtr<fn()>>,
    ) {
        let token = token.const_cast();
        let callback = callback.as_pointer();
        std___cpp2rust_stop_callback::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_stop_callback__lambda_at_std_future_cpp_87_33__::__VTABLE_0,
        ));
        field!(this, callback_).write((*callback.upgrade().deref()).move_from());
        std_shared_ptr_std___cpp2rust_stop_state_::constructor_10(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(token, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        if (!({
            operator_eq_76(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        })) && ({
            std___cpp2rust_stop_state::add(
                LvalueRef::bind(
                    ({
                        std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(LvalueRef::bind(
                            field_ptr!(this, state_),
                        ))
                    }),
                ),
                (field_ptr!(this, __base)),
            )
        }) {
            ({
                std_stop_callback__lambda_at_std_future_cpp_87_33__::run_virtual(LvalueRef::bind(
                    this.clone(),
                ))
            });
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(48)]
pub struct std_stop_callback__lambda_at_std_future_cpp_87_33__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_stop_callback,
    #[offset(25)]
    #[byte_size(1)]
    callback_: FnPtr<fn()>,
    #[offset(32)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_stop_state_,
}
impl std_stop_callback__lambda_at_std_future_cpp_87_33__ {
    const __VTABLE_0: std___cpp2rust_stop_callback_VTable = std___cpp2rust_stop_callback_VTable {
        __type: TypeInfo::of::<std_stop_callback__lambda_at_std_future_cpp_87_33__>(
            c"St13stop_callbackIZZ4mainENK3$_0clESt10stop_tokenEUlvE_E",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_stop_callback__lambda_at_std_future_cpp_87_33__>(
                offset_of_field!(std_stop_callback__lambda_at_std_future_cpp_87_33__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_stop_callback__lambda_at_std_future_cpp_87_33__>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        run: |__this| {
            std_stop_callback__lambda_at_std_future_cpp_87_33__::run(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std_stop_callback__lambda_at_std_future_cpp_87_33__>(
                        offset_of_field!(
                            std_stop_callback__lambda_at_std_future_cpp_87_33__,
                            __base
                        ),
                    ),
            ))
        },
    };
    pub fn run_virtual(this: LvalueRef<std_stop_callback__lambda_at_std_future_cpp_87_33__>) {
        std___cpp2rust_stop_callback::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_stop_callback> for std_stop_callback__lambda_at_std_future_cpp_87_33__ {
    fn upcast(
        __p: Ptr<std_stop_callback__lambda_at_std_future_cpp_87_33__>,
    ) -> Ptr<std___cpp2rust_stop_callback> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_stop_callback__lambda_at_std_future_cpp_87_33__>
    for std___cpp2rust_stop_callback
{
    fn downcast(
        __p: Ptr<std___cpp2rust_stop_callback>,
    ) -> Ptr<std_stop_callback__lambda_at_std_future_cpp_87_33__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_stop_callback__lambda_at_std_future_cpp_87_33__>(
                offset_of_field!(std_stop_callback__lambda_at_std_future_cpp_87_33__, __base),
            )
        })
    }
}
impl Polymorphic for std_stop_callback__lambda_at_std_future_cpp_87_33__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std_stop_callback__lambda_at_std_future_cpp_87_33__>,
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
impl std_stop_callback__lambda_at_std_future_cpp_87_33__ {
    fn run(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({ ({ ((*this.upgrade().deref()).callback_).clone() }).call() });
    }
}
impl Destructible for std_stop_callback__lambda_at_std_future_cpp_87_33__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_stop_callback__lambda_at_std_future_cpp_87_33__::__VTABLE_0,
        ));
        if !({
            operator_eq_76(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ({
                std___cpp2rust_stop_state::erase(
                    LvalueRef::bind(
                        ({
                            std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(
                                LvalueRef::bind(field_ptr!(this, state_)),
                            )
                        }),
                    ),
                    (field_ptr!(this, __base)),
                )
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_stop_token {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_stop_state_,
}
impl std_stop_token {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_stop_token>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_stop_state_::swap(
                LvalueRef::bind(field_ptr!(this, state_)),
                LvalueRef::bind(field_ptr!(other, state_)),
            )
        });
    }
    pub fn stop_requested(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (!({
            operator_eq_76(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        })) && ({
            std___cpp2rust_stop_state::is_requested(LvalueRef::bind(
                ({
                    std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(LvalueRef::bind(
                        field_ptr!(this, state_),
                    ))
                }),
            ))
        });
    }
    pub fn stop_possible(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (!({
            operator_eq_76(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        })) && ({
            std___cpp2rust_stop_state::is_possible(LvalueRef::bind(
                ({
                    std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(LvalueRef::bind(
                        field_ptr!(this, state_),
                    ))
                }),
            ))
        });
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_stop_token>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            operator_eq_75(
                LvalueRef::bind(field_ptr!(this, state_)),
                LvalueRef::bind(field_ptr!(other, state_)),
            )
        });
    }
    fn constructor_2(
        this: Ptr<Self>,
        state: LvalueRef<Const<std_shared_ptr_std___cpp2rust_stop_state_>>,
    ) {
        let state = state.const_cast();
        std_shared_ptr_std___cpp2rust_stop_state_::constructor_10(
            field_ptr!(this, state_),
            LvalueRef::bind((state).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_stop_token>>) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std___cpp2rust_stop_state_::constructor_10(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_stop_token>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_stop_state_::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
}
impl Default for std_stop_token {
    fn default() -> Self {
        {
            std_stop_token {
                state_: <std_shared_ptr_std___cpp2rust_stop_state_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_stop_source {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_stop_state_,
}
impl std_stop_source {
    pub fn constructor_1(this: Ptr<Self>) {
        ({ make_shared_71(field_ptr!(this, state_)) });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        ({
            std___cpp2rust_stop_state::add_source(
                LvalueRef::bind(
                    ({
                        std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(LvalueRef::bind(
                            field_ptr!(this, state_),
                        ))
                    }),
                ),
                1,
            )
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: std_nostopstate_t) {
        field!(this, state_).write(<std_shared_ptr_std___cpp2rust_stop_state_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_stop_source>>) {
        let other = other.const_cast();
        std_shared_ptr_std___cpp2rust_stop_state_::constructor_10(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(other, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        if !({
            operator_eq_76(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ({
                std___cpp2rust_stop_state::add_source(
                    LvalueRef::bind(
                        ({
                            std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(
                                LvalueRef::bind(field_ptr!(this, state_)),
                            )
                        }),
                    ),
                    1,
                )
            });
        }
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_stop_source>) {
        let other = other.as_pointer();
        std_shared_ptr_std___cpp2rust_stop_state_::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(other, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_stop_source>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_stop_state_::swap(
                LvalueRef::bind(field_ptr!(this, state_)),
                LvalueRef::bind(field_ptr!(other, state_)),
            )
        });
    }
    pub fn get_token(this: LvalueRef<Const<Self>>, __return: Ptr<std_stop_token>) {
        let this = this.const_cast();
        std_stop_token::constructor_2(__return.clone(), LvalueRef::bind(field_ptr!(this, state_)));
        return;
    }
    pub fn stop_possible(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({
            operator_eq_76(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        });
    }
    pub fn stop_requested(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (!({
            operator_eq_76(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        })) && ({
            std___cpp2rust_stop_state::is_requested(LvalueRef::bind(
                ({
                    std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(LvalueRef::bind(
                        field_ptr!(this, state_),
                    ))
                }),
            ))
        });
    }
    pub fn request_stop(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (!({
            operator_eq_76(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        })) && ({
            std___cpp2rust_stop_state::request(LvalueRef::bind(
                ({
                    std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(LvalueRef::bind(
                        field_ptr!(this, state_),
                    ))
                }),
            ))
        });
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_stop_source>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            operator_eq_75(
                LvalueRef::bind(field_ptr!(this, state_)),
                LvalueRef::bind(field_ptr!(other, state_)),
            )
        });
    }
}
impl Destructible for std_stop_source {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !({
            operator_eq_76(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ({
                std___cpp2rust_stop_state::add_source(
                    LvalueRef::bind(
                        ({
                            std_shared_ptr_std___cpp2rust_stop_state_::operator_arrow(
                                LvalueRef::bind(field_ptr!(this, state_)),
                            )
                        }),
                    ),
                    -1_i32,
                )
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
    }
}
impl CopyAssignable for std_stop_source {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_stop_source>>,
    ) -> LvalueRef<std_stop_source> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_72: Value<std_stop_source > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_stop_source::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_72,
                        std_stop_source::constructor_3(
                            __tmp_72.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_stop_source {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_stop_source>,
    ) -> LvalueRef<std_stop_source> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_73: Value<std_stop_source > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_stop_source::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_73,
                        std_stop_source::constructor_4(
                            __tmp_73.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_stop_callback__lambda_at_std_future_cpp_87_33__ {}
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
    pub fn wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_cv_status {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        let time = time.const_cast();
        let end: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(
            ({ __cpp2rust_system_time_83(LvalueRef::bind((time).clone())) }),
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
            temporary!(__tmp_74: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            libcc2rs::is_lt(
                ({
                    temporary!(
                        __tmp_74 = Rc::new(RefCell::new(({ std_chrono_steady_clock::now() })))
                    );
                    operator_cmp_13(
                        LvalueRef::bind(__tmp_74.as_pointer()),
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
}
impl Destructible for std_condition_variable {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        0;
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(120)]
pub struct std_barrier__lambda_at_std_future_cpp_68_21__ {
    #[offset(0)]
    #[byte_size(40)]
    mutex_: std_mutex,
    #[offset(40)]
    #[byte_size(48)]
    cond_: std_condition_variable,
    #[offset(88)]
    #[byte_size(8)]
    completion_: FnPtr<fn()>,
    #[offset(96)]
    expected_: isize,
    #[offset(104)]
    left_: isize,
    #[offset(112)]
    phase_: usize,
}
impl std_barrier__lambda_at_std_future_cpp_68_21__ {
    pub fn constructor_1(this: Ptr<Self>, mut expected: isize, completion: FnPtr<fn()>) {
        let completion: Value<FnPtr<fn()>> = Rc::new(RefCell::new(completion));
        std_mutex::constructor_1(field_ptr!(this, mutex_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
            }
        });
        std_condition_variable::constructor_1(field_ptr!(this, cond_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cond_)));
            }
        });
        field!(this, completion_).write((*completion.borrow()).move_from());
        field!(this, expected_).write(expected);
        field!(this, left_).write(expected);
        field!(this, phase_).write(0_usize);
    }
    pub fn arrive_and_wait(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        let mut phase: usize = this.with(|__s| __s.phase_);
        ({
            std_barrier__lambda_at_std_future_cpp_68_21__::arrive_locked(
                LvalueRef::bind(this.clone()),
                1_isize,
            )
        });
        'loop_: while (this.with(|__s| __s.phase_) == phase) {
            ({
                std_condition_variable::wait(
                    LvalueRef::bind(field_ptr!(this, cond_)),
                    LvalueRef::bind(lock.as_pointer()),
                )
            });
        }
    }
    fn arrive_locked(this: LvalueRef<Self>, mut n: isize) {
        let this = this.as_pointer();
        {
            field!(this, left_).with_mut(|__v| *__v = *__v - n)
        };
        if (this.with(|__s| __s.left_) == 0_isize) {
            ({ ({ ((*this.upgrade().deref()).completion_).clone() }).call() });
            field!(this, left_).write(this.with(|__s| __s.expected_));
            field!(this, phase_).with_mut(|__v| {
                __v.prefix_inc();
            });
            ({ std_condition_variable::notify_all(LvalueRef::bind(field_ptr!(this, cond_))) });
        }
    }
}
impl std_jthread {
    pub fn constructor_2_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std_stop_source::constructor_1(field_ptr!(this, stop_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stop_)));
            }
        });
        ({
            std_jthread::start_18_class__lambda_at_std_future_cpp_58_21_(
                field_ptr!(this, thread_),
                LvalueRef::bind(field_ptr!(this, stop_)),
                RvalueRef::bind((f).clone()),
            )
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
            }
        });
    }
}
impl std_jthread {
    pub fn constructor_2_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std_stop_source::constructor_1(field_ptr!(this, stop_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stop_)));
            }
        });
        ({
            std_jthread::start_18_class__lambda_at_std_future_cpp_72_22_(
                field_ptr!(this, thread_),
                LvalueRef::bind(field_ptr!(this, stop_)),
                RvalueRef::bind((f).clone()),
            )
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
            }
        });
    }
}
impl std_jthread {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        f: RvalueRef<FnPtr<fn(ParameterObject<std_stop_token>)>>,
    ) {
        let f = f.as_pointer();
        std_stop_source::constructor_1(field_ptr!(this, stop_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stop_)));
            }
        });
        ({
            std_jthread::start_18_class__lambda_at_std_future_cpp_86_20_(
                field_ptr!(this, thread_),
                LvalueRef::bind(field_ptr!(this, stop_)),
                RvalueRef::bind((f).clone()),
            )
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_jthread {
    #[offset(0)]
    #[byte_size(16)]
    stop_: std_stop_source,
    #[offset(16)]
    #[byte_size(8)]
    thread_: std_thread,
}
impl std_jthread {
    pub fn constructor_1(this: Ptr<Self>) {
        std_stop_source::constructor_2(
            field_ptr!(this, stop_),
            nostopstate_93.with(|rc| *rc.borrow()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stop_)));
            }
        });
        field!(this, thread_).write(<std_thread>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_jthread>) {
        let _a0 = _a0.as_pointer();
        std_stop_source::constructor_4(
            field_ptr!(this, stop_),
            RvalueRef::bind(field_ptr!(_a0, stop_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stop_)));
            }
        });
        std_thread::constructor_4(
            field_ptr!(this, thread_),
            RvalueRef::bind(field_ptr!(_a0, thread_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
            }
        });
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_jthread>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_stop_source::swap(
                LvalueRef::bind(field_ptr!(this, stop_)),
                LvalueRef::bind(field_ptr!(other, stop_)),
            )
        });
        ({
            std_thread::swap(
                LvalueRef::bind(field_ptr!(this, thread_)),
                LvalueRef::bind(field_ptr!(other, thread_)),
            )
        });
    }
    pub fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_thread::joinable(LvalueRef::bind(field_ptr!(this, thread_))) });
    }
    pub fn join(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_thread::join(LvalueRef::bind(field_ptr!(this, thread_))) });
    }
    pub fn detach(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_thread::detach(LvalueRef::bind(field_ptr!(this, thread_))) });
    }
    pub fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.const_cast();
        return ({ std_thread::get_id(LvalueRef::bind(field_ptr!(this, thread_))) });
    }
    pub fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        return ({ std_thread::native_handle(LvalueRef::bind(field_ptr!(this, thread_))) });
    }
    pub fn get_stop_source(this: LvalueRef<Self>, __return: Ptr<std_stop_source>) {
        let this = this.as_pointer();
        std_stop_source::constructor_3(__return.clone(), LvalueRef::bind(field_ptr!(this, stop_)));
        return;
    }
    pub fn get_stop_token(this: LvalueRef<Const<Self>>, __return: Ptr<std_stop_token>) {
        let this = this.const_cast();
        ({
            std_stop_source::get_token(LvalueRef::bind(field_ptr!(this, stop_)), __return.clone())
        });
        return;
    }
    pub fn request_stop(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return ({ std_stop_source::request_stop(LvalueRef::bind(field_ptr!(this, stop_))) });
    }
    pub fn hardware_concurrency() -> u32 {
        return ({ std_thread::hardware_concurrency() });
    }
    fn stop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ({ std_jthread::joinable(LvalueRef::bind(this.clone())) }) {
            ({ std_jthread::request_stop(LvalueRef::bind(this.clone())) });
            ({ std_jthread::join(LvalueRef::bind(this.clone())) });
        }
    }
    fn start_18_class__lambda_at_std_future_cpp_58_21_(
        __return: Ptr<std_thread>,
        stop: LvalueRef<std_stop_source>,
        f: RvalueRef<FnPtr<fn()>>,
    ) {
        let stop = stop.as_pointer();
        let f = f.as_pointer();
        {
            std_thread::constructor_2_6(__return.clone(), RvalueRef::bind((f).clone()));
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn start_18_class__lambda_at_std_future_cpp_72_22_(
        __return: Ptr<std_thread>,
        stop: LvalueRef<std_stop_source>,
        f: RvalueRef<FnPtr<fn()>>,
    ) {
        let stop = stop.as_pointer();
        let f = f.as_pointer();
        {
            std_thread::constructor_2_7(__return.clone(), RvalueRef::bind((f).clone()));
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn start_18_class__lambda_at_std_future_cpp_86_20_(
        __return: Ptr<std_thread>,
        stop: LvalueRef<std_stop_source>,
        f: RvalueRef<FnPtr<fn(ParameterObject<std_stop_token>)>>,
    ) {
        let stop = stop.as_pointer();
        let f = f.as_pointer();
        {
            {
                temporary!(__tmp_75: Value<std_stop_token > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_thread::constructor_2_8(
                    __return.clone(),
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind(temporary!(
                        __tmp_75,
                        ({
                            std_stop_source::get_token(
                                LvalueRef::bind((stop).clone()),
                                __tmp_75.as_pointer(),
                            )
                        })
                    )),
                )
            };
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Destructible for std_jthread {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({ std_jthread::stop(LvalueRef::bind(this.clone())) });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stop_)));
    }
}
impl MoveAssignable for std_jthread {
    fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_jthread>) -> LvalueRef<std_jthread> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_76: Value<std_jthread > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_jthread::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_76,
                        std_jthread::constructor_4(
                            __tmp_76.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
pub type std_future_errc = i32;
pub const std_future_errc_future_already_retrieved: std_future_errc = 1;
pub const std_future_errc_promise_already_satisfied: std_future_errc = 2;
pub const std_future_errc_no_state: std_future_errc = 3;
pub const std_future_errc_broken_promise: std_future_errc = 4;
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_future_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_future_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_category>(c"St26__cpp2rust_future_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_category>() {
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
            let __p = (__this).derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_future_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_future_category>(
                    offset_of_field!(std___cpp2rust_future_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_future_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_future_category>(
                        offset_of_field!(std___cpp2rust_future_category, __base),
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
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_future_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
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
impl Upcast<std_error_category> for std___cpp2rust_future_category {
    fn upcast(__p: Ptr<std___cpp2rust_future_category>) -> Ptr<std_error_category> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_future_category> for std_error_category {
    fn downcast(__p: Ptr<std_error_category>) -> Ptr<std___cpp2rust_future_category> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_future_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_future_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_future_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"future");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        'switch: {
            match { ((code) as std_future_errc) } {
                __v if __v == std_future_errc_broken_promise => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Broken promise")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == std_future_errc_future_already_retrieved => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Future already retrieved"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == std_future_errc_promise_already_satisfied => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Promise already satisfied"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == std_future_errc_no_state => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"No associated state")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                _ => {}
            }
        };
        __return.write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"Unknown error")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_future_category::__VTABLE_0));
    }
}
pub fn future_category_94() -> LvalueRef<Const<std_error_category>> {
    let _ = category_95.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_95.with(|v| v.as_pointer()), __base));
}
pub fn make_error_code_65(mut e: std_future_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            (e as i32),
            LvalueRef::bind(({ future_category_94() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_future_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
    #[offset(40)]
    #[byte_size(16)]
    code_: std_error_code,
}
impl std_future_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_future_error>(c"St12future_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_future_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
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
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_future_error {
    fn upcast(__p: Ptr<std_future_error>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_future_error> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_future_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_future_error {
    fn upcast(__p: Ptr<std_future_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_future_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_future_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base))
        })
    }
}
impl Polymorphic for std_future_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_future_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_future_error {
    fn delete_virtual(__p: Ptr<std_future_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_future_error {
    fn destroy_virtual(this: LvalueRef<std_future_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_future_error {
    pub fn constructor_1(this: Ptr<Self>, mut e: std_future_errc) {
        {
            temporary!(__tmp_79: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_78: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_77: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_logic_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_77 = Rc::new(RefCell::new({
                        let mut __s =
                            (Ptr::<i8>::from_string_literal(b"std::future_error: ")).to_c_bytes();
                        __s.extend_from_slice(
                            (&(*temporary!(
                                __tmp_78,
                                ({
                                    std_error_code::message(
                                        LvalueRef::bind(temporary!(
                                            __tmp_79 =
                                                Rc::new(RefCell::new(({ make_error_code_65(e,) })))
                                        )),
                                        __tmp_78.as_pointer(),
                                    )
                                })
                            )
                            .upgrade()
                            .deref())),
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
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write(({ make_error_code_65(e) }));
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_future_error>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_4(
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
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write(_a0.with(|__s| __s.code_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_future_error>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_5(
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
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
pub type std_future_status = i32;
pub const std_future_status_ready: std_future_status = 0;
pub const std_future_status_timeout: std_future_status = 1;
pub const std_future_status_deferred: std_future_status = 2;
pub type std_launch = i32;
pub const std_launch_async: std_launch = 1;
pub const std_launch_deferred: std_launch = 2;
pub fn operator_bitand_96(mut a: std_launch, mut b: std_launch) -> std_launch {
    return (((a as i32) & (b as i32)) as std_launch);
}
pub fn operator_bitor_97(mut a: std_launch, mut b: std_launch) -> std_launch {
    return (((a as i32) | (b as i32)) as std_launch);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_future_void_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_void_,
}
impl Upcast<std___cpp2rust_future_void_> for std_future_void_ {
    fn upcast(__p: Ptr<std_future_void_>) -> Ptr<std___cpp2rust_future_void_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_future_void_> for std___cpp2rust_future_void_ {
    fn downcast(__p: Ptr<std___cpp2rust_future_void_>) -> Ptr<std_future_void_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_future_void_>(offset_of_field!(std_future_void_, __base))
        })
    }
}
impl std_future_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let state = state.as_pointer();
        {
            temporary!(__tmp_80: Value<std_shared_ptr_std___cpp2rust_future_state_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_void_::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_80,
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(
                        __tmp_80.as_pointer(),
                        RvalueRef::bind((state).clone())
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_future_void_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_void_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn get(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_void_::state(LvalueRef::bind(field_ptr!(this, __base))) });
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(RvalueRef::bind(
                field_ptr!(field_ptr!(this, __base), state_)
            ))
        );
        ({
            std___cpp2rust_future_state_void_::get(LvalueRef::bind(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                        LvalueRef::bind(state.as_pointer()),
                    )
                }),
            ))
        });
    }
}
impl MoveAssignable for std_future_void_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_future_void_>,
    ) -> LvalueRef<std_future_void_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        assign!(
            *field_ptr!(field_ptr!(this, __base), state_) =
                RvalueRef(*field_ptr!(field_ptr!(other, __base), state_))
        );
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_future_void_ {
    fn default() -> Self {
        {
            std_future_void_ {
                __base: <std___cpp2rust_future_void_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_future_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_int_,
}
impl Upcast<std___cpp2rust_future_int_> for std_future_int_ {
    fn upcast(__p: Ptr<std_future_int_>) -> Ptr<std___cpp2rust_future_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_future_int_> for std___cpp2rust_future_int_ {
    fn downcast(__p: Ptr<std___cpp2rust_future_int_>) -> Ptr<std_future_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_future_int_>(offset_of_field!(std_future_int_, __base))
        })
    }
}
impl std_future_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let state = state.as_pointer();
        {
            temporary!(__tmp_81: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_int_::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_81,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                        __tmp_81.as_pointer(),
                        RvalueRef::bind((state).clone())
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_future_int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_int_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_int_::state(LvalueRef::bind(field_ptr!(this, __base))) });
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(RvalueRef::bind(
                field_ptr!(field_ptr!(this, __base), state_)
            ))
        );
        return (({
            std___cpp2rust_future_state_int_::get(LvalueRef::bind(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                        LvalueRef::bind(state.as_pointer()),
                    )
                }),
            ))
        })
        .as_pointer()
        .read());
    }
}
impl MoveAssignable for std_future_int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_future_int_>,
    ) -> LvalueRef<std_future_int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        assign!(
            *field_ptr!(field_ptr!(this, __base), state_) =
                RvalueRef(*field_ptr!(field_ptr!(other, __base), state_))
        );
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_future_int_ {
    fn default() -> Self {
        {
            std_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base:
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl
    Upcast<
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > for std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn upcast(
        __p: Ptr<std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) -> Ptr<
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    for std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn downcast(
        __p: Ptr< std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) -> Ptr<std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)))
    }
}
impl std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    ) {
        let state = state.as_pointer();
        {
            temporary!(__tmp_82: Value<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_82, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(__tmp_82.as_pointer(), RvalueRef::bind((state ).clone() )) )) )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn get(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::state ( LvalueRef::bind(field_ptr!(this , __base) ) , )
        });
        object!(state, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(RvalueRef::bind(field_ptr!(field_ptr!(this , __base) , state_) )));
        __return .write ( (( { std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_arrow ( LvalueRef::bind(state .as_pointer() ) , ) } ) ) , ) } ) ).as_pointer().with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
        return;
    }
}
impl Default for std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn default() -> Self {
        {
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { __base : <std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_future_long_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_long_,
}
impl Upcast<std___cpp2rust_future_long_> for std_future_long_ {
    fn upcast(__p: Ptr<std_future_long_>) -> Ptr<std___cpp2rust_future_long_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_future_long_> for std___cpp2rust_future_long_ {
    fn downcast(__p: Ptr<std___cpp2rust_future_long_>) -> Ptr<std_future_long_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_future_long_>(offset_of_field!(std_future_long_, __base))
        })
    }
}
impl std_future_long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_long__>,
    ) {
        let state = state.as_pointer();
        {
            temporary!(__tmp_83: Value<std_shared_ptr_std___cpp2rust_future_state_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_long_::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_83,
                    std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(
                        __tmp_83.as_pointer(),
                        RvalueRef::bind((state).clone())
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_future_long_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_long_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn get(this: LvalueRef<Self>) -> i64 {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_long_::state(LvalueRef::bind(field_ptr!(this, __base))) });
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(RvalueRef::bind(
                field_ptr!(field_ptr!(this, __base), state_)
            ))
        );
        return (({
            std___cpp2rust_future_state_long_::get(LvalueRef::bind(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_long__::operator_arrow(
                        LvalueRef::bind(state.as_pointer()),
                    )
                }),
            ))
        })
        .as_pointer()
        .read());
    }
}
impl Default for std_future_long_ {
    fn default() -> Self {
        {
            std_future_long_ {
                __base: <std___cpp2rust_future_long_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_future_int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_int_ref_,
}
impl Upcast<std___cpp2rust_future_int_ref_> for std_future_int_ref_ {
    fn upcast(__p: Ptr<std_future_int_ref_>) -> Ptr<std___cpp2rust_future_int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_future_int_ref_> for std___cpp2rust_future_int_ref_ {
    fn downcast(__p: Ptr<std___cpp2rust_future_int_ref_>) -> Ptr<std_future_int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_future_int_ref_>(offset_of_field!(std_future_int_ref_, __base))
        })
    }
}
impl std_future_int_ref_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int_ref__>,
    ) {
        let state = state.as_pointer();
        {
            temporary!(__tmp_84: Value<std_shared_ptr_std___cpp2rust_future_state_int_ref__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_int_ref_::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_84,
                    std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_12(
                        __tmp_84.as_pointer(),
                        RvalueRef::bind((state).clone())
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_future_int_ref_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_int_ref_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_int_ref_::state(LvalueRef::bind(field_ptr!(this, __base))) });
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_12(RvalueRef::bind(
                field_ptr!(field_ptr!(this, __base), state_)
            ))
        );
        return LvalueRef::bind(
            ({
                std___cpp2rust_future_state_int_ref_::get(LvalueRef::bind(
                    ({
                        std_shared_ptr_std___cpp2rust_future_state_int_ref__::operator_arrow(
                            LvalueRef::bind(state.as_pointer()),
                        )
                    }),
                ))
            })
            .as_pointer(),
        );
    }
}
impl Default for std_future_int_ref_ {
    fn default() -> Self {
        {
            std_future_int_ref_ {
                __base: <std___cpp2rust_future_int_ref_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_shared_future_void_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_void_,
}
impl Upcast<std___cpp2rust_future_void_> for std_shared_future_void_ {
    fn upcast(__p: Ptr<std_shared_future_void_>) -> Ptr<std___cpp2rust_future_void_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_shared_future_void_> for std___cpp2rust_future_void_ {
    fn downcast(__p: Ptr<std___cpp2rust_future_void_>) -> Ptr<std_shared_future_void_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_shared_future_void_>(offset_of_field!(
                std_shared_future_void_,
                __base
            ))
        })
    }
}
impl std_shared_future_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, other: RvalueRef<std_future_void_>) {
        let other = other.as_pointer();
        {
            temporary!(__tmp_85: Value<std_shared_ptr_std___cpp2rust_future_state_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_void_::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_85,
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(
                        __tmp_85.as_pointer(),
                        RvalueRef::bind(field_ptr!(field_ptr!(other, __base), state_))
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn get(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        ({
            std___cpp2rust_future_state_void_::get(LvalueRef::bind(
                ({ std___cpp2rust_future_void_::state(LvalueRef::bind(field_ptr!(this, __base))) })
                    .as_pointer(),
            ))
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_shared_future_void_>>) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_future_void_::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_shared_future_void_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_void_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Default for std_shared_future_void_ {
    fn default() -> Self {
        {
            std_shared_future_void_ {
                __base: <std___cpp2rust_future_void_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_shared_future_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_int_,
}
impl Upcast<std___cpp2rust_future_int_> for std_shared_future_int_ {
    fn upcast(__p: Ptr<std_shared_future_int_>) -> Ptr<std___cpp2rust_future_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_shared_future_int_> for std___cpp2rust_future_int_ {
    fn downcast(__p: Ptr<std___cpp2rust_future_int_>) -> Ptr<std_shared_future_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_shared_future_int_>(offset_of_field!(
                std_shared_future_int_,
                __base
            ))
        })
    }
}
impl std_shared_future_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_shared_future_int_>>) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_future_int_::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_shared_future_int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_int_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Default for std_shared_future_int_ {
    fn default() -> Self {
        {
            std_shared_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base:
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl
    Upcast<
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > for std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn upcast(
        __p: Ptr<
            std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) -> Ptr<
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    for std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn downcast(
        __p: Ptr< std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) -> Ptr<std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)))
    }
}
impl std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Default
    for std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn default() -> Self {
        {
            std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { __base : <std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_shared_future_long_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_long_,
}
impl Upcast<std___cpp2rust_future_long_> for std_shared_future_long_ {
    fn upcast(__p: Ptr<std_shared_future_long_>) -> Ptr<std___cpp2rust_future_long_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_shared_future_long_> for std___cpp2rust_future_long_ {
    fn downcast(__p: Ptr<std___cpp2rust_future_long_>) -> Ptr<std_shared_future_long_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_shared_future_long_>(offset_of_field!(
                std_shared_future_long_,
                __base
            ))
        })
    }
}
impl std_shared_future_long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_shared_future_long_>>) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_future_long_::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_shared_future_long_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_long_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Default for std_shared_future_long_ {
    fn default() -> Self {
        {
            std_shared_future_long_ {
                __base: <std___cpp2rust_future_long_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_shared_future_int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_int_ref_,
}
impl Upcast<std___cpp2rust_future_int_ref_> for std_shared_future_int_ref_ {
    fn upcast(__p: Ptr<std_shared_future_int_ref_>) -> Ptr<std___cpp2rust_future_int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_shared_future_int_ref_> for std___cpp2rust_future_int_ref_ {
    fn downcast(__p: Ptr<std___cpp2rust_future_int_ref_>) -> Ptr<std_shared_future_int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_shared_future_int_ref_>(offset_of_field!(
                std_shared_future_int_ref_,
                __base
            ))
        })
    }
}
impl std_shared_future_int_ref_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_shared_future_int_ref_>>) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_future_int_ref_::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_shared_future_int_ref_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_int_ref_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Default for std_shared_future_int_ref_ {
    fn default() -> Self {
        {
            std_shared_future_int_ref_ {
                __base: <std___cpp2rust_future_int_ref_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_promise_void_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_promise_void_,
}
impl Upcast<std___cpp2rust_promise_void_> for std_promise_void_ {
    fn upcast(__p: Ptr<std_promise_void_>) -> Ptr<std___cpp2rust_promise_void_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_promise_void_> for std___cpp2rust_promise_void_ {
    fn downcast(__p: Ptr<std___cpp2rust_promise_void_>) -> Ptr<std_promise_void_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_promise_void_>(offset_of_field!(std_promise_void_, __base))
        })
    }
}
impl std_promise_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_promise_void_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std_promise_void_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_promise_void_::constructor_2(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_promise_void_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_void__::swap(
                LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
                LvalueRef::bind(field_ptr!(field_ptr!(other, __base), state_)),
            )
        });
    }
    pub fn set_value(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_future_state_void_::set(LvalueRef::bind(
                ({
                    std___cpp2rust_promise_void_::state(LvalueRef::bind(field_ptr!(this, __base)))
                })
                .as_pointer(),
            ))
        });
        ({
            std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                        LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
                    )
                }),
                __base
            )))
        });
    }
    pub fn set_value_at_thread_exit(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_future_state_void_::set(LvalueRef::bind(
                ({
                    std___cpp2rust_promise_void_::state(LvalueRef::bind(field_ptr!(this, __base)))
                })
                .as_pointer(),
            ))
        });
        ({
            std___cpp2rust_promise_void_::finish_at_thread_exit(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        });
    }
}
impl MoveAssignable for std_promise_void_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_promise_void_>,
    ) -> LvalueRef<std_promise_void_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_86: Value<std_promise_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_promise_void_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_86,
                        std_promise_void_::constructor_2(
                            __tmp_86.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_promise_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_promise_int_,
}
impl Upcast<std___cpp2rust_promise_int_> for std_promise_int_ {
    fn upcast(__p: Ptr<std_promise_int_>) -> Ptr<std___cpp2rust_promise_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_promise_int_> for std___cpp2rust_promise_int_ {
    fn downcast(__p: Ptr<std___cpp2rust_promise_int_>) -> Ptr<std_promise_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_promise_int_>(offset_of_field!(std_promise_int_, __base))
        })
    }
}
impl std_promise_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_promise_int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std_promise_int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_promise_int_::constructor_2(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn set_value_8(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std___cpp2rust_future_state_int_::set_1_int(
                LvalueRef::bind(
                    ({
                        std___cpp2rust_promise_int_::state(LvalueRef::bind(field_ptr!(
                            this, __base
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((value).clone()),
            )
        });
        ({
            std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                        LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
                    )
                }),
                __base
            )))
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_promise_int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_promise_int_ref_,
}
impl Upcast<std___cpp2rust_promise_int_ref_> for std_promise_int_ref_ {
    fn upcast(__p: Ptr<std_promise_int_ref_>) -> Ptr<std___cpp2rust_promise_int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_promise_int_ref_> for std___cpp2rust_promise_int_ref_ {
    fn downcast(__p: Ptr<std___cpp2rust_promise_int_ref_>) -> Ptr<std_promise_int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_promise_int_ref_>(offset_of_field!(std_promise_int_ref_, __base))
        })
    }
}
impl std_promise_int_ref_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_promise_int_ref_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std_promise_int_ref_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_promise_int_ref_::constructor_2(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn set_value(this: LvalueRef<Self>, value: LvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std___cpp2rust_future_state_int_ref_::set(
                LvalueRef::bind(
                    ({
                        std___cpp2rust_promise_int_ref_::state(LvalueRef::bind(field_ptr!(
                            this, __base
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((value).clone()),
            )
        });
        ({
            std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_int_ref__::operator_arrow(
                        LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
                    )
                }),
                __base
            )))
        });
    }
}
impl std_packaged_task_int__int__int__ {
    pub fn constructor_2_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>) {
        let f = f.as_pointer();
        ({ make_shared_72(field_ptr!(this, state_)) });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___::constructor_3_2(field_ptr!(this, task_), ({ let __p = Ptr::alloc(<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_packaged_task_int__int__int__ { #[offset(0)] #[byte_size(16)] state_ : std_shared_ptr_std___cpp2rust_future_state_int__ , #[offset(16)] #[byte_size(8)] task_ : std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ , }
impl std_packaged_task_int__int__int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, state_).write(<std_shared_ptr_std___cpp2rust_future_state_int__>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___::constructor_1_1(field_ptr!(this, task_)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_packaged_task_int__int__int__>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___::constructor_6(field_ptr!(this, task_), RvalueRef::bind(field_ptr!(_a0 , task_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
            }
        });
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_packaged_task_int__int__int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(field_ptr!(this, state_)),
                LvalueRef::bind(field_ptr!(other, state_)),
            )
        });
        ({
            std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___::swap ( LvalueRef::bind(field_ptr!(this , task_) ) , LvalueRef ::bind ( field_ptr!(other , task_) ) , )
        });
    }
    pub fn get_future(this: LvalueRef<Self>, __return: Ptr<std_future_int_>) {
        let this = this.as_pointer();
        ({ std_packaged_task_int__int__int__::check(LvalueRef::bind(this.clone())) });
        ({
            std___cpp2rust_future_base::retrieve(LvalueRef::bind(field_ptr!(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                        LvalueRef::bind(field_ptr!(this, state_)),
                    )
                }),
                __base
            )))
        });
        {
            temporary!(__tmp_87: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_future_int_::constructor_2(
                __return.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_87,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                        __tmp_87.as_pointer(),
                        LvalueRef::bind(field_ptr!(this, state_))
                    )
                )),
            )
        };
        return;
    }
    pub fn operator_call(this: LvalueRef<Self>, mut args_0: i32, mut args_1: i32) {
        let this = this.as_pointer();
        ({ std_packaged_task_int__int__int__::check(LvalueRef::bind(this.clone())) });
        ({
            std___cpp2rust_task_int__int__int_::run_virtual(
                LvalueRef::bind(
                    ({
                        std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , task_) ) , )
                    }),
                ),
                LvalueRef::bind(
                    ({
                        std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(
                            LvalueRef::bind(field_ptr!(this, state_)),
                        )
                    })
                    .as_pointer(),
                ),
                args_0,
                args_1,
            )
        });
        ({
            std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                        LvalueRef::bind(field_ptr!(this, state_)),
                    )
                }),
                __base
            )))
        });
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if ({
            operator_eq_78(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
    }
}
impl Destructible for std_packaged_task_int__int__int__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !({
            operator_eq_78(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ({
                std___cpp2rust_future_base::abandon(LvalueRef::bind(field_ptr!(
                    ({
                        std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, state_)),
                        )
                    }),
                    __base
                )))
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
    }
}
impl MoveAssignable for std_packaged_task_int__int__int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_packaged_task_int__int__int__>,
    ) -> LvalueRef<std_packaged_task_int__int__int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_88: Value<std_packaged_task_int__int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_packaged_task_int__int__int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_88,
                        std_packaged_task_int__int__int__::constructor_4(
                            __tmp_88.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(112)]
pub struct std___cpp2rust_future_base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_future_base_VTable>,
    #[offset(8)]
    #[byte_size(40)]
    mutex_: std_mutex,
    #[offset(48)]
    #[byte_size(48)]
    cond_: std_condition_variable,
    #[offset(96)]
    #[byte_size(8)]
    exception_: ExceptionPtr,
    #[offset(104)]
    claimed_: bool,
    #[offset(105)]
    ready_: bool,
    #[offset(106)]
    retrieved_: bool,
}
pub struct std___cpp2rust_future_base_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___cpp2rust_future_base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_future_base>),
    pub __destroy: fn(Ptr<std___cpp2rust_future_base>),
    pub is_deferred: fn(LvalueRef<Const<std___cpp2rust_future_base>>) -> bool,
    pub complete: fn(LvalueRef<std___cpp2rust_future_base>),
}
impl std___cpp2rust_future_base {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_base>(c"St22__cpp2rust_future_base"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() {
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
        is_deferred: |__this| {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
        },
        complete: |__this| {
            std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
        },
    };
    pub fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_future_base>>) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().is_deferred;
        __f(this)
    }
    pub fn complete_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().complete;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_future_base {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_future_base>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_future_base {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        std_mutex::constructor_1(field_ptr!(this, mutex_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
            }
        });
        std_condition_variable::constructor_1(field_ptr!(this, cond_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cond_)));
            }
        });
        field!(this, exception_).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
            }
        });
        field!(this, claimed_).write(false);
        field!(this, ready_).write(false);
        field!(this, retrieved_).write(false);
    }
    pub fn is_deferred(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn complete(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn wait(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_base::complete_virtual(LvalueRef::bind(this.clone())) });
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        'loop_: while !(this.with(|__s| __s.ready_)) {
            ({
                std_condition_variable::wait(
                    LvalueRef::bind(field_ptr!(this, cond_)),
                    LvalueRef::bind(lock.as_pointer()),
                )
            });
        }
    }
    pub fn claim(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if this.with(|__s| __s.claimed_) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(
                        __p.clone(),
                        std_future_errc_promise_already_satisfied,
                    );
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        field!(this, claimed_).write(true);
    }
    pub fn unclaim(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        field!(this, claimed_).write(false);
    }
    pub fn finish(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        field!(this, ready_).write(true);
        ({ std_condition_variable::notify_all(LvalueRef::bind(field_ptr!(this, cond_))) });
    }
    pub fn set_exception(this: LvalueRef<Self>, exception: ExceptionPtr) {
        let this = this.as_pointer();
        let exception: Value<ExceptionPtr> = Rc::new(RefCell::new(exception));
        ({ std___cpp2rust_future_base::claim(LvalueRef::bind(this.clone())) });
        field!(this, exception_).write({ (*exception.borrow()).clone() });
    }
    pub fn abandon(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            object!(
                lock,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
            );
            if this.with(|__s| __s.claimed_) {
                return;
            }
            field!(this, claimed_).write(true);
        }
        {
            temporary!(__tmp_89: Value<std_future_error > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = ({
                temporary!(
                    __tmp_89,
                    std_future_error::constructor_1(
                        __tmp_89.as_pointer(),
                        std_future_errc_broken_promise
                    )
                );
                make_exception_ptr_98(ParameterObject::bind(__tmp_89.as_pointer()))
            });
            field!(this, exception_).write(__rhs)
        };
        ({ std___cpp2rust_future_base::finish(LvalueRef::bind(this.clone())) });
    }
    pub fn retrieve(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if this.with(|__s| __s.retrieved_) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(
                        __p.clone(),
                        std_future_errc_future_already_retrieved,
                    );
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        field!(this, retrieved_).write(true);
    }
    pub fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if {
            temporary!(__tmp_90: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !(((*this.upgrade().deref()).exception_)
                == (*temporary!(__tmp_90 = Rc::new(RefCell::new(ExceptionPtr::default())))
                    .upgrade()
                    .deref()))
        } {
            libcc2rs::rethrow_exception((this.with(|__s| __s.exception_.clone())));
        }
    }
    pub fn wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_future_status {
        let this = this.as_pointer();
        let time = time.const_cast();
        if ({ std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind(this.clone())) }) {
            return std_future_status_deferred;
        }
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        'loop_: while !(this.with(|__s| __s.ready_)) {
            if (({
                std_condition_variable::wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(field_ptr!(this , cond_) ) , LvalueRef ::bind ( lock .as_pointer() ) , LvalueRef ::bind ( (time ).clone() ) , )
            }) == std_cv_status_timeout)
                && (!(this.with(|__s| __s.ready_)))
            {
                return std_future_status_timeout;
            }
        }
        return std_future_status_ready;
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(112)]
pub struct std___cpp2rust_future_state_void_ {
    #[offset(0)]
    #[byte_size(112)]
    pub __base: std___cpp2rust_future_base,
}
impl std___cpp2rust_future_state_void_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable =
        std___cpp2rust_future_base_VTable {
            __type: TypeInfo::of::<std___cpp2rust_future_state_void_>(
                c"St23__cpp2rust_future_stateIvE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_future_state_void_>(
                    offset_of_field!(std___cpp2rust_future_state_void_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_void_>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_future_state_void_>(
                    offset_of_field!(std___cpp2rust_future_state_void_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_future_state_void_>(
                    offset_of_field!(std___cpp2rust_future_state_void_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            is_deferred: |__this| {
                std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
            },
            complete: |__this| {
                std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
            },
        };
}
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_future_state_void_ {
    fn upcast(__p: Ptr<std___cpp2rust_future_state_void_>) -> Ptr<std___cpp2rust_future_base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_future_state_void_> for std___cpp2rust_future_base {
    fn downcast(__p: Ptr<std___cpp2rust_future_base>) -> Ptr<std___cpp2rust_future_state_void_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_future_state_void_>(offset_of_field!(
                std___cpp2rust_future_state_void_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_future_state_void_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_future_state_void_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_future_state_void_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_state_void_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_void_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_void_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_void_ {
    pub fn set(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_base::claim(LvalueRef::bind(field_ptr!(this, __base))) });
    }
    pub fn get(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_base::wait(LvalueRef::bind(field_ptr!(this, __base))) });
        ({ std___cpp2rust_future_base::rethrow(LvalueRef::bind(field_ptr!(this, __base))) });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_future_base::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_void_::__VTABLE_0));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(120)]
pub struct std___cpp2rust_future_state_int_ {
    #[offset(0)]
    #[byte_size(112)]
    pub __base: std___cpp2rust_future_base,
    #[offset(112)]
    #[byte_size(8)]
    value_: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_future_state_int_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_int_>(c"St23__cpp2rust_future_stateIiE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(
                std___cpp2rust_future_state_int_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(
                std___cpp2rust_future_state_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(
                std___cpp2rust_future_state_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
        },
        complete: |__this| {
            std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
        },
    };
}
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_future_state_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_future_state_int_>) -> Ptr<std___cpp2rust_future_base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_future_state_int_> for std___cpp2rust_future_base {
    fn downcast(__p: Ptr<std___cpp2rust_future_base>) -> Ptr<std___cpp2rust_future_state_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(
                std___cpp2rust_future_state_int_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_future_state_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_future_state_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_future_state_int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_state_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_base::wait(LvalueRef::bind(field_ptr!(this, __base))) });
        ({ std___cpp2rust_future_base::rethrow(LvalueRef::bind(field_ptr!(this, __base))) });
        return LvalueRef::bind(
            ({
                std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                    field_ptr!(this, value_),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_future_base::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_int_::__VTABLE_0));
        std_unique_ptr_int__std_default_delete_int__::constructor_1_1(field_ptr!(this, value_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value_)));
            }
        });
    }
    pub fn set_1_int(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({ std___cpp2rust_future_base::claim(LvalueRef::bind(field_ptr!(this, __base))) });
        match ::libcc2rs::catch::<()>(&["..."], || {
            ({
                std_unique_ptr_int__std_default_delete_int__::reset(
                    LvalueRef::bind(field_ptr!(this, value_)),
                    Ptr::alloc((value.read())),
                )
            });
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                ({
                    std___cpp2rust_future_base::unclaim(LvalueRef::bind(field_ptr!(this, __base)))
                });
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
    pub fn set_result_2_class_std___cpp2rust_async_call_int__int__ptr__int___int__ref(
        this: LvalueRef<Self>,
        f: LvalueRef<std___cpp2rust_async_call_int__int__ptr__int___int_>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            temporary!(__tmp_91: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_91 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_async_call_int__int__ptr__int___int_::operator_call(
                                LvalueRef::bind((f).clone()),
                            )
                        })
                    ))
                );
                std___cpp2rust_future_state_int_::set_1_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(__tmp_91.as_pointer()),
                )
            })
        };
    }
    pub fn set_result_2_class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23___ref(
        this: LvalueRef<Self>,
        f: LvalueRef<std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            temporary!(__tmp_92: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_92 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__ :: operator_call ( LvalueRef::bind((f ).clone()) , )
                        })
                    ))
                );
                std___cpp2rust_future_state_int_::set_1_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(__tmp_92.as_pointer()),
                )
            })
        };
    }
    pub fn set_result_2_class__lambda_at_future_475_34__ref(
        this: LvalueRef<Self>,
        f: LvalueRef<FnPtr<fn() -> i32>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            temporary!(__tmp_93: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_93 = Rc::new(RefCell::new(
                        ({ ({ (*f.upgrade().deref()).clone() }).call() })
                    ))
                );
                std___cpp2rust_future_state_int_::set_1_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(__tmp_93.as_pointer()),
                )
            })
        };
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(120)]
pub struct std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(112)] pub __base : std___cpp2rust_future_base , #[offset(112)] #[byte_size(8)] value_ : std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St23__cpp2rust_future_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()), ) },complete: |__this, |  { std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()), ) },};
}
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_future_base >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_future_base {  fn downcast(__p: Ptr< std___cpp2rust_future_base > ) -> Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl Polymorphic for std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn delete_virtual(
        __p: Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_base::wait(LvalueRef::bind(field_ptr!(this, __base))) });
        ({ std___cpp2rust_future_base::rethrow(LvalueRef::bind(field_ptr!(this, __base))) });
        return LvalueRef ::bind ( (( { std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(field_ptr!(this , value_) ) , ) } ) ).as_pointer() ) ;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_future_base::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_1(field_ptr!(this, value_)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value_)));
            }
        });
    }
    pub fn set_1_class_std_basic_string_char_(this: LvalueRef<Self>, value: RvalueRef<Vec<i8>>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({ std___cpp2rust_future_base::claim(LvalueRef::bind(field_ptr!(this, __base))) });
        match ::libcc2rs::catch::<()>(&["..."], || {
            ({
                std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____::reset ( LvalueRef::bind(field_ptr!(this , value_) ) , Ptr::alloc( value.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) , )
            });
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                ({
                    std___cpp2rust_future_base::unclaim(LvalueRef::bind(field_ptr!(this, __base)))
                });
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
    pub fn set_result_2_class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr__ref(
        this: LvalueRef<Self>,
        f: LvalueRef<std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ >,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            temporary!(__tmp_94: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_94, std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ :: operator_call ( LvalueRef::bind((f ).clone()) , __tmp_94.as_pointer() , ) );
                std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::set_1_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( __tmp_94.as_pointer() ) , )
            })
        };
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(120)]
pub struct std___cpp2rust_future_state_long_ {
    #[offset(0)]
    #[byte_size(112)]
    pub __base: std___cpp2rust_future_base,
    #[offset(112)]
    #[byte_size(8)]
    value_: std_unique_ptr_long__std_default_delete_long__,
}
impl std___cpp2rust_future_state_long_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable =
        std___cpp2rust_future_base_VTable {
            __type: TypeInfo::of::<std___cpp2rust_future_state_long_>(
                c"St23__cpp2rust_future_stateIlE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_future_state_long_>(
                    offset_of_field!(std___cpp2rust_future_state_long_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_long_>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_future_state_long_>(
                    offset_of_field!(std___cpp2rust_future_state_long_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_future_state_long_>(
                    offset_of_field!(std___cpp2rust_future_state_long_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            is_deferred: |__this| {
                std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
            },
            complete: |__this| {
                std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
            },
        };
}
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_future_state_long_ {
    fn upcast(__p: Ptr<std___cpp2rust_future_state_long_>) -> Ptr<std___cpp2rust_future_base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_future_state_long_> for std___cpp2rust_future_base {
    fn downcast(__p: Ptr<std___cpp2rust_future_base>) -> Ptr<std___cpp2rust_future_state_long_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_future_state_long_>(offset_of_field!(
                std___cpp2rust_future_state_long_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_future_state_long_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_future_state_long_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_future_state_long_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_state_long_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_long_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_long_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_long_ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<i64> {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_base::wait(LvalueRef::bind(field_ptr!(this, __base))) });
        ({ std___cpp2rust_future_base::rethrow(LvalueRef::bind(field_ptr!(this, __base))) });
        return LvalueRef::bind(
            ({
                std_unique_ptr_long__std_default_delete_long__::operator_deref(LvalueRef::bind(
                    field_ptr!(this, value_),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_future_base::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_long_::__VTABLE_0));
        std_unique_ptr_long__std_default_delete_long__::constructor_1_1(field_ptr!(this, value_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value_)));
            }
        });
    }
    pub fn set_1_long(this: LvalueRef<Self>, value: RvalueRef<i64>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({ std___cpp2rust_future_base::claim(LvalueRef::bind(field_ptr!(this, __base))) });
        match ::libcc2rs::catch::<()>(&["..."], || {
            ({
                std_unique_ptr_long__std_default_delete_long__::reset(
                    LvalueRef::bind(field_ptr!(this, value_)),
                    Ptr::alloc((value.read())),
                )
            });
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                ({
                    std___cpp2rust_future_base::unclaim(LvalueRef::bind(field_ptr!(this, __base)))
                });
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
    pub fn set_result_2_class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49___ref(
        this: LvalueRef<Self>,
        f: LvalueRef<std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            temporary!(__tmp_95: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_95 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__ :: operator_call ( LvalueRef::bind((f ).clone()) , )
                        })
                    ))
                );
                std___cpp2rust_future_state_long_::set_1_long(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(__tmp_95.as_pointer()),
                )
            })
        };
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(120)]
pub struct std___cpp2rust_future_state_int_ref_ {
    #[offset(0)]
    #[byte_size(112)]
    pub __base: std___cpp2rust_future_base,
    #[offset(112)]
    #[byte_size(8)]
    value_: Ptr<i32>,
}
impl std___cpp2rust_future_state_int_ref_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_int_ref_>(
            c"St23__cpp2rust_future_stateIRiE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_ref_>(
                offset_of_field!(std___cpp2rust_future_state_int_ref_, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_ref_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_ref_>(
                offset_of_field!(std___cpp2rust_future_state_int_ref_, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_ref_>(
                offset_of_field!(std___cpp2rust_future_state_int_ref_, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
        },
        complete: |__this| {
            std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
        },
    };
}
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_future_state_int_ref_ {
    fn upcast(__p: Ptr<std___cpp2rust_future_state_int_ref_>) -> Ptr<std___cpp2rust_future_base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_future_state_int_ref_> for std___cpp2rust_future_base {
    fn downcast(__p: Ptr<std___cpp2rust_future_base>) -> Ptr<std___cpp2rust_future_state_int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_future_state_int_ref_>(offset_of_field!(
                std___cpp2rust_future_state_int_ref_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_future_state_int_ref_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_future_state_int_ref_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_future_state_int_ref_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_state_int_ref_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ref_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_int_ref_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ref_ {
    pub fn set(this: LvalueRef<Self>, value: LvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({ std___cpp2rust_future_base::claim(LvalueRef::bind(field_ptr!(this, __base))) });
        field!(this, value_).write(((value).clone()));
    }
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_base::wait(LvalueRef::bind(field_ptr!(this, __base))) });
        ({ std___cpp2rust_future_base::rethrow(LvalueRef::bind(field_ptr!(this, __base))) });
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_future_base::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_int_ref_::__VTABLE_0));
        field!(this, value_).write(Ptr::<i32>::null());
    }
}
pub fn __cpp2rust_set_result_99(
    state: LvalueRef<std___cpp2rust_future_state_int_>,
    f: LvalueRef<std___cpp2rust_async_call_int__int__ptr__int___int_>,
) {
    let state = state.as_pointer();
    let f = f.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ({
            std___cpp2rust_future_state_int_::set_result_2_class_std___cpp2rust_async_call_int__int__ptr__int___int__ref ( LvalueRef::bind((state ).clone()) , LvalueRef ::bind ( (f ).clone() ) , )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            ({
                std___cpp2rust_future_base::set_exception(
                    LvalueRef::bind(field_ptr!(state, __base)),
                    libcc2rs::current_exception(),
                )
            });
        }
        _ => unreachable!(),
    };
}
pub fn __cpp2rust_set_result_100(
    state: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    f: LvalueRef<std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ >,
) {
    let state = state.as_pointer();
    let f = f.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ({
            std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::set_result_2_class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr__ref ( LvalueRef::bind((state ).clone()) , LvalueRef ::bind ( (f ).clone() ) , )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            ({
                std___cpp2rust_future_base::set_exception(
                    LvalueRef::bind(field_ptr!(state, __base)),
                    libcc2rs::current_exception(),
                )
            });
        }
        _ => unreachable!(),
    };
}
pub fn __cpp2rust_set_result_101(
    state: LvalueRef<std___cpp2rust_future_state_int_>,
    f: LvalueRef<std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__>,
) {
    let state = state.as_pointer();
    let f = f.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ({
            std___cpp2rust_future_state_int_::set_result_2_class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23___ref ( LvalueRef::bind((state ).clone()) , LvalueRef ::bind ( (f ).clone() ) , )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            ({
                std___cpp2rust_future_base::set_exception(
                    LvalueRef::bind(field_ptr!(state, __base)),
                    libcc2rs::current_exception(),
                )
            });
        }
        _ => unreachable!(),
    };
}
pub fn __cpp2rust_set_result_102(
    state: LvalueRef<std___cpp2rust_future_state_int_>,
    f: RvalueRef<FnPtr<fn() -> i32>>,
) {
    let state = state.as_pointer();
    let f = f.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ({
            std___cpp2rust_future_state_int_::set_result_2_class__lambda_at_future_475_34__ref(
                LvalueRef::bind((state).clone()),
                LvalueRef::bind((f).clone()),
            )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            ({
                std___cpp2rust_future_base::set_exception(
                    LvalueRef::bind(field_ptr!(state, __base)),
                    libcc2rs::current_exception(),
                )
            });
        }
        _ => unreachable!(),
    };
}
pub fn __cpp2rust_set_result_103(
    state: LvalueRef<std___cpp2rust_future_state_long_>,
    f: LvalueRef<std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__>,
) {
    let state = state.as_pointer();
    let f = f.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ({
            std___cpp2rust_future_state_long_::set_result_2_class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49___ref ( LvalueRef::bind((state ).clone()) , LvalueRef ::bind ( (f ).clone() ) , )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            ({
                std___cpp2rust_future_base::set_exception(
                    LvalueRef::bind(field_ptr!(state, __base)),
                    libcc2rs::current_exception(),
                )
            });
        }
        _ => unreachable!(),
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_future_void_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_void__,
}
impl std___cpp2rust_future_void_ {
    pub fn wait(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        ({
            std___cpp2rust_future_base::wait(LvalueRef::bind(field_ptr!(
                ({ std___cpp2rust_future_void_::state(LvalueRef::bind(this.clone()),) })
                    .as_pointer(),
                __base
            )))
        });
    }
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let state = state.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind((state).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_void_> {
        let this = this.const_cast();
        if ({
            operator_eq_77(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            ({
                std_shared_ptr_std___cpp2rust_future_state_void__::operator_deref(LvalueRef::bind(
                    field_ptr!(this, state_),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_future_void_>>) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_10(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_future_void_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
}
impl Default for std___cpp2rust_future_void_ {
    fn default() -> Self {
        {
            std___cpp2rust_future_void_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_void__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_future_int_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_future_int_ {
    pub fn valid(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({
            operator_eq_78(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        });
    }
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let state = state.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind((state).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.const_cast();
        if ({
            operator_eq_78(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(LvalueRef::bind(
                    field_ptr!(this, state_),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_future_int_>>) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_future_int_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
}
impl Default for std___cpp2rust_future_int_ {
    fn default() -> Self {
        {
            std___cpp2rust_future_int_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_int__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(16)] state_ : std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    ) {
        let state = state.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(field_ptr!(this, state_), RvalueRef::bind((state ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }    fn state ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = this.const_cast();
        if ({
            operator_eq_79(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef ::bind ( (( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(field_ptr!(this , state_) ) , ) } ) ).as_pointer() ) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_10(field_ptr!(this, state_), LvalueRef::bind(field_ptr!(_a0 , state_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(field_ptr!(this, state_), RvalueRef::bind(field_ptr!(_a0 , state_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn wait_for_3_long_struct_std_ratio_1_(
        this: LvalueRef<Const<Self>>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) -> std_future_status {
        let this = this.const_cast();
        let time = time.const_cast();
        return {
            temporary!(__tmp_96: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = field_ptr!((( { std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::state ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() , __base) ;
                temporary!(
                    __tmp_96 = Rc::new(RefCell::new(
                        ({ __cpp2rust_deadline_84(LvalueRef::bind((time).clone()),) })
                    ))
                );
                std___cpp2rust_future_base::wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_96.as_pointer() ) , )
            })
        };
    }
}
impl Default
    for std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn default() -> Self {
        {
            std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { state_ : <std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_future_long_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_long__,
}
impl std___cpp2rust_future_long_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_long__>,
    ) {
        let state = state.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind((state).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_long_> {
        let this = this.const_cast();
        if ({
            operator_eq_80(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            ({
                std_shared_ptr_std___cpp2rust_future_state_long__::operator_deref(LvalueRef::bind(
                    field_ptr!(this, state_),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_future_long_>>) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_10(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_future_long_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
}
impl Default for std___cpp2rust_future_long_ {
    fn default() -> Self {
        {
            std___cpp2rust_future_long_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_long__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_future_int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_int_ref__,
}
impl std___cpp2rust_future_int_ref_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int_ref__>,
    ) {
        let state = state.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind((state).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_int_ref_> {
        let this = this.const_cast();
        if ({
            operator_eq_81(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            ({
                std_shared_ptr_std___cpp2rust_future_state_int_ref__::operator_deref(
                    LvalueRef::bind(field_ptr!(this, state_)),
                )
            })
            .as_pointer(),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_future_int_ref_>>) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_10(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_future_int_ref_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
}
impl Default for std___cpp2rust_future_int_ref_ {
    fn default() -> Self {
        {
            std___cpp2rust_future_int_ref_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_int_ref__>::default(),
            }
        }
    }
}
impl std_future_void_ {
    pub fn share(this: LvalueRef<Self>, __return: Ptr<std_shared_future_void_>) {
        let this = this.as_pointer();
        std_shared_future_void_::constructor_2(__return.clone(), RvalueRef::bind((this).clone()));
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_promise_void_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_void__,
}
impl std___cpp2rust_promise_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        ({ make_shared_73(field_ptr!(this, state_)) });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_promise_void_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn get_future(this: LvalueRef<Self>, __return: Ptr<std_future_void_>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_future_base::retrieve(LvalueRef::bind(field_ptr!(
                ({ std___cpp2rust_promise_void_::state(LvalueRef::bind(this.clone()),) })
                    .as_pointer(),
                __base
            )))
        });
        {
            temporary!(__tmp_97: Value<std_shared_ptr_std___cpp2rust_future_state_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_future_void_::constructor_2(
                __return.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_97,
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_10(
                        __tmp_97.as_pointer(),
                        LvalueRef::bind(field_ptr!(this, state_))
                    )
                )),
            )
        };
        return;
    }
    fn state(this: LvalueRef<Self>) -> LvalueRef<std___cpp2rust_future_state_void_> {
        let this = this.as_pointer();
        if ({
            operator_eq_77(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            ({
                std_shared_ptr_std___cpp2rust_future_state_void__::operator_deref(LvalueRef::bind(
                    field_ptr!(this, state_),
                ))
            })
            .as_pointer(),
        );
    }
    fn finish_at_thread_exit(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_void__::constructor_10(LvalueRef::bind(
                field_ptr!(this, state_)
            ))
        );
        ({
            __cpp2rust_at_thread_exit_86(lambda!(
                {
                    #[copy_constructor(
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_10
                    )]
                    #[move_constructor(
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_12
                    )]
                    let state: Value<
                        std_shared_ptr_std___cpp2rust_future_state_void__,
                    > = Rc::new(RefCell::new({
                        let __v: Value<std_shared_ptr_std___cpp2rust_future_state_void__> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_10(
                            __v.as_pointer(),
                            LvalueRef::bind(state.as_pointer()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }));
                },
                || {
                    ({
                        std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                            ({
                                std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                                    LvalueRef::bind(state.as_pointer()),
                                )
                            }),
                            __base
                        )))
                    });
                }
            ))
        });
    }
}
impl Destructible for std___cpp2rust_promise_void_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !({
            operator_eq_77(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ({
                std___cpp2rust_future_base::abandon(LvalueRef::bind(field_ptr!(
                    ({
                        std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, state_)),
                        )
                    }),
                    __base
                )))
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_promise_int_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_promise_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        ({ make_shared_72(field_ptr!(this, state_)) });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_promise_int_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn get_future(this: LvalueRef<Self>, __return: Ptr<std_future_int_>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_future_base::retrieve(LvalueRef::bind(field_ptr!(
                ({ std___cpp2rust_promise_int_::state(LvalueRef::bind(this.clone()),) })
                    .as_pointer(),
                __base
            )))
        });
        {
            temporary!(__tmp_98: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_future_int_::constructor_2(
                __return.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_98,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                        __tmp_98.as_pointer(),
                        LvalueRef::bind(field_ptr!(this, state_))
                    )
                )),
            )
        };
        return;
    }
    fn state(this: LvalueRef<Self>) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.as_pointer();
        if ({
            operator_eq_78(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(LvalueRef::bind(
                    field_ptr!(this, state_),
                ))
            })
            .as_pointer(),
        );
    }
}
impl Destructible for std___cpp2rust_promise_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !({
            operator_eq_78(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ({
                std___cpp2rust_future_base::abandon(LvalueRef::bind(field_ptr!(
                    ({
                        std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, state_)),
                        )
                    }),
                    __base
                )))
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_promise_int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_int_ref__,
}
impl std___cpp2rust_promise_int_ref_ {
    pub fn constructor_1(this: Ptr<Self>) {
        ({ make_shared_74(field_ptr!(this, state_)) });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_promise_int_ref_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn get_future(this: LvalueRef<Self>, __return: Ptr<std_future_int_ref_>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_future_base::retrieve(LvalueRef::bind(field_ptr!(
                ({ std___cpp2rust_promise_int_ref_::state(LvalueRef::bind(this.clone()),) })
                    .as_pointer(),
                __base
            )))
        });
        {
            temporary!(__tmp_99: Value<std_shared_ptr_std___cpp2rust_future_state_int_ref__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_future_int_ref_::constructor_2(
                __return.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_99,
                    std_shared_ptr_std___cpp2rust_future_state_int_ref__::constructor_10(
                        __tmp_99.as_pointer(),
                        LvalueRef::bind(field_ptr!(this, state_))
                    )
                )),
            )
        };
        return;
    }
    fn state(this: LvalueRef<Self>) -> LvalueRef<std___cpp2rust_future_state_int_ref_> {
        let this = this.as_pointer();
        if ({
            operator_eq_81(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            ({
                std_shared_ptr_std___cpp2rust_future_state_int_ref__::operator_deref(
                    LvalueRef::bind(field_ptr!(this, state_)),
                )
            })
            .as_pointer(),
        );
    }
}
impl Destructible for std___cpp2rust_promise_int_ref_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !({
            operator_eq_81(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ({
                std___cpp2rust_future_base::abandon(LvalueRef::bind(field_ptr!(
                    ({
                        std_shared_ptr_std___cpp2rust_future_state_int_ref__::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, state_)),
                        )
                    }),
                    __base
                )))
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_task_int__int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_task_int__int__int__VTable>,
}
pub struct std___cpp2rust_task_int__int__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_task_int__int__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_task_int__int__int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_task_int__int__int_>),
    pub run: fn(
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
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_task_int__int__int_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            run: |__this, __a0, __a1, __a2| pure_virtual_call(),
        };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_task_int__int__int_>,
        __a0: LvalueRef<std___cpp2rust_future_state_int_>,
        __a1: i32,
        __a2: i32,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this, __a0, __a1, __a2)
    }
}
impl Polymorphic for std___cpp2rust_task_int__int__int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_task_int__int__int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_task_int__int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_task_int__int__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_task_int__int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_task_int__int__int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_task_int__int__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_task_int__int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_task_int__int__int_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_task_int__int__int_::__VTABLE_0));
    }
}
impl std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_task_int__int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_task_int__int__int_,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<fn(i32, i32) -> i32>,
}
impl std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    const __VTABLE_0: std___cpp2rust_task_int__int__int__VTable =
        std___cpp2rust_task_int__int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_,
            >(c"St24__cpp2rust_task_functionIZ4mainE3$_0iJiiEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>(offset_of_field!(std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>() { return Some(Box::new(__p.clone())); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_task_int__int__int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>(offset_of_field!(std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_, __base));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>(offset_of_field!(std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            run: |__this, __a0, __a1, __a2| {
                std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>(offset_of_field!(std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_, __base))), __a0,__a1,__a2,)
            },
        };
    pub fn run_virtual(
        this: LvalueRef<
            std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_,
        >,
        __a0: LvalueRef<std___cpp2rust_future_state_int_>,
        __a1: i32,
        __a2: i32,
    ) {
        std___cpp2rust_task_int__int__int_::run_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
            __a2,
        )
    }
}
impl Upcast<std___cpp2rust_task_int__int__int_>
    for std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>,
    ) -> Ptr<std___cpp2rust_task_int__int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>
    for std___cpp2rust_task_int__int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_task_int__int__int_>,
    ) -> Ptr<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>(offset_of_field!(std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_, __base)))
    }
}
impl Polymorphic for std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>,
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
impl std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ {
    pub fn run(
        this: LvalueRef<Self>,
        state: LvalueRef<std___cpp2rust_future_state_int_>,
        args_1: i32,
        args_2: i32,
    ) {
        let this = this.as_pointer();
        let state = state.as_pointer();
        let args_1: Value<i32> = Rc::new(RefCell::new(args_1));
        let args_2: Value<i32> = Rc::new(RefCell::new(args_2));
        {
            temporary!(__tmp_100: Value<FnPtr<fn() -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_100 = Rc::new(RefCell::new(lambda!(
                        {
                            let this_ : Value<Ptr< std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_ > > = Rc::new(RefCell::new((this ).clone())) ;
                            let args_1: Ptr<i32> = args_1.as_pointer();
                            let args_2: Ptr<i32> = args_2.as_pointer();
                        },
                        || -> i32 {
                            return ({
                                __invoke_r_35(
                                    LvalueRef::bind({ field_ptr!((*this_.borrow()), f_) }),
                                    RvalueRef::bind((args_1).clone()),
                                    RvalueRef::bind((args_2).clone()),
                                )
                            });
                        }
                    )))
                );
                __cpp2rust_set_result_102(
                    LvalueRef::bind((state).clone()),
                    RvalueRef::bind(__tmp_100.as_pointer()),
                )
            })
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_task_int__int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_task_int__int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_task_function__lambda_at_std_future_cpp_36_42___int__int__int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(144)]
pub struct std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    #[offset(0)]
    #[byte_size(120)]
    pub __base: std___cpp2rust_future_state_int_,
    #[offset(120)]
    #[byte_size(16)]
    f_: std___cpp2rust_async_call_int__int__ptr__int___int_,
    #[offset(136)]
    #[byte_size(1)]
    called_: std_atomic_bool_,
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >(c"St25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiPFiiEJiEEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>() { return Some(Box::new(__p.clone())); }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| {
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::is_deferred(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base))), )
        },
        complete: |__this| {
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::complete(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base))), )
        },
    };
    pub fn is_deferred_virtual(
        this: LvalueRef<Const<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>>,
    ) -> bool {
        std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
    pub fn complete_virtual(
        this: LvalueRef<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        std___cpp2rust_future_base::complete_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_future_state_int_>
    for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) -> Ptr<std___cpp2rust_future_state_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl
    Downcast<
        std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    > for std___cpp2rust_future_state_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_future_state_int_>,
    ) -> Ptr<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base)))
    }
}
impl Upcast<std___cpp2rust_future_base>
    for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) -> Ptr<std___cpp2rust_future_base> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl
    Downcast<
        std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
    > for std___cpp2rust_future_base
{
    fn downcast(
        __p: Ptr<std___cpp2rust_future_base>,
    ) -> Ptr<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base)))
    }
}
impl Polymorphic
    for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    fn delete_virtual(
        __p: Ptr<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        f: RvalueRef<std___cpp2rust_async_call_int__int__ptr__int___int_>,
    ) {
        let f = f.as_pointer();
        std___cpp2rust_future_state_int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).clone());
        std_atomic_bool_::constructor_2(field_ptr!(this, called_), false);
    }
    pub fn is_deferred(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
                LvalueRef::bind(field_ptr!(field_ptr!(this, called_), __base)),
                memory_order_seq_cst_61.with(|rc| *rc.borrow()),
            )
        });
    }
    pub fn complete(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !({
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange(
                LvalueRef::bind(field_ptr!(field_ptr!(this, called_), __base)),
                true,
                memory_order_seq_cst_61.with(|rc| *rc.borrow()),
            )
        }) {
            ({
                __cpp2rust_set_result_99(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    LvalueRef::bind(field_ptr!(this, f_)),
                )
            });
            ({
                std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(152)]
pub struct std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { #[offset(0)] #[byte_size(120)] pub __base : std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(120)] #[byte_size(24)] f_ : std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ , #[offset(144)] #[byte_size(1)] called_ : std_atomic_bool_ , }
impl std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(c"St25__cpp2rust_deferred_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEESt21__cpp2rust_async_callIS5_Z4mainE3$_0JiPKcEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)).derived_ptr::<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(offset_of_field!(std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)).derived_ptr::<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(offset_of_field!(std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)).derived_ptr::<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(offset_of_field!(std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::is_deferred(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)).derived_ptr::<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(offset_of_field!(std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base))), ) },complete: |__this, |  { std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::complete(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)).derived_ptr::<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(offset_of_field!(std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base))), ) },}; pub  fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>>, )  -> bool { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))), ) } pub  fn complete_virtual(this: LvalueRef<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>, ) { std___cpp2rust_future_base::complete_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))), ) } }
impl Upcast<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ {  fn upcast(__p: Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > ) -> Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__> for std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn downcast(__p: Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(offset_of_field!(std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base))) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ {  fn upcast(__p: Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > ) -> Ptr< std___cpp2rust_future_base >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__> for std___cpp2rust_future_base {  fn downcast(__p: Ptr< std___cpp2rust_future_base > ) -> Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)).derived_ptr::<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(offset_of_field!(std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base))) } }
impl Polymorphic for std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ {  fn delete_virtual(__p: Ptr< std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { pub  fn constructor_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ >, ) { let f = f.as_pointer(); std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::__VTABLE_0)); field!(this, f_).write(((*f.upgrade().deref()) ).clone() ); std_atomic_bool_::constructor_2(field_ptr!(this, called_), false ) ;
} pub fn is_deferred ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( { std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(field_ptr!(field_ptr!(this , called_) , __base) ) , memory_order_seq_cst_61 .with(|rc| *rc.borrow()) , ) } ) ) ;
} pub fn complete ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( { std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange ( LvalueRef::bind(field_ptr!(field_ptr!(this , called_) , __base) ) , true , memory_order_seq_cst_61 .with(|rc| *rc.borrow()) , ) } ) ) { ( { __cpp2rust_set_result_100 ( LvalueRef ::bind ( field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(this , f_) ) , ) } ) ;
( { std___cpp2rust_future_base::finish ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) } ) ;
} } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(128)]
pub struct std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___
{
    #[offset(0)]
    #[byte_size(120)]
    pub __base: std___cpp2rust_future_state_int_,
    #[offset(120)]
    #[byte_size(2)]
    f_: std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__,
    #[offset(122)]
    #[byte_size(1)]
    called_: std_atomic_bool_,
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(c"St25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::is_deferred(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base))), ) },complete: |__this, |  { std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::complete(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base))), ) },}; pub  fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>>, )  -> bool { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))), ) } pub  fn complete_virtual(this: LvalueRef<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>, ) { std___cpp2rust_future_base::complete_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))), ) } }
impl Upcast<std___cpp2rust_future_state_int_> for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ {  fn upcast(__p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > ) -> Ptr< std___cpp2rust_future_state_int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___> for std___cpp2rust_future_state_int_ {  fn downcast(__p: Ptr< std___cpp2rust_future_state_int_ > ) -> Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base))) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ {  fn upcast(__p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > ) -> Ptr< std___cpp2rust_future_base >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___> for std___cpp2rust_future_base {  fn downcast(__p: Ptr< std___cpp2rust_future_base > ) -> Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base))) } }
impl Polymorphic for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { pub  fn constructor_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__ >, ) { let f = f.as_pointer(); std___cpp2rust_future_state_int_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::__VTABLE_0)); field!(this, f_).write(((*f.upgrade().deref()) ).clone() ); std_atomic_bool_::constructor_2(field_ptr!(this, called_), false ) ;
} pub fn is_deferred ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( { std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(field_ptr!(field_ptr!(this , called_) , __base) ) , memory_order_seq_cst_61 .with(|rc| *rc.borrow()) , ) } ) ) ;
} pub fn complete ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( { std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange ( LvalueRef::bind(field_ptr!(field_ptr!(this , called_) , __base) ) , true , memory_order_seq_cst_61 .with(|rc| *rc.borrow()) , ) } ) ) { ( { __cpp2rust_set_result_101 ( LvalueRef ::bind ( field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(this , f_) ) , ) } ) ;
( { std___cpp2rust_future_base::finish ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) } ) ;
} } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(152)]
pub struct std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___
{
    #[offset(0)]
    #[byte_size(120)]
    pub __base: std___cpp2rust_future_state_long_,
    #[offset(120)]
    #[byte_size(24)]
    f_: std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__,
    #[offset(144)]
    #[byte_size(1)]
    called_: std_atomic_bool_,
}
impl std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(c"St25__cpp2rust_deferred_stateIlSt21__cpp2rust_async_callIlZ4mainE3$_0JEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_long_>(offset_of_field!(std___cpp2rust_future_state_long_, __base)).derived_ptr::<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(offset_of_field!(std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_long_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_long_>(offset_of_field!(std___cpp2rust_future_state_long_, __base)).derived_ptr::<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(offset_of_field!(std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_long_>(offset_of_field!(std___cpp2rust_future_state_long_, __base)).derived_ptr::<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(offset_of_field!(std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::is_deferred(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_future_state_long_>(offset_of_field!(std___cpp2rust_future_state_long_, __base)).derived_ptr::<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(offset_of_field!(std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base))), ) },complete: |__this, |  { std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::complete(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_future_state_long_>(offset_of_field!(std___cpp2rust_future_state_long_, __base)).derived_ptr::<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(offset_of_field!(std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base))), ) },}; pub  fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>>, )  -> bool { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))), ) } pub  fn complete_virtual(this: LvalueRef<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>, ) { std___cpp2rust_future_base::complete_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))), ) } }
impl Upcast<std___cpp2rust_future_state_long_> for std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ {  fn upcast(__p: Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > ) -> Ptr< std___cpp2rust_future_state_long_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___> for std___cpp2rust_future_state_long_ {  fn downcast(__p: Ptr< std___cpp2rust_future_state_long_ > ) -> Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(offset_of_field!(std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base))) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ {  fn upcast(__p: Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > ) -> Ptr< std___cpp2rust_future_base >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___> for std___cpp2rust_future_base {  fn downcast(__p: Ptr< std___cpp2rust_future_base > ) -> Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_long_>(offset_of_field!(std___cpp2rust_future_state_long_, __base)).derived_ptr::<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(offset_of_field!(std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base))) } }
impl Polymorphic for std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { pub  fn constructor_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__ >, ) { let f = f.as_pointer(); std___cpp2rust_future_state_long_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::__VTABLE_0)); field!(this, f_).write(((*f.upgrade().deref()) ).clone() ); std_atomic_bool_::constructor_2(field_ptr!(this, called_), false ) ;
} pub fn is_deferred ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( { std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(field_ptr!(field_ptr!(this , called_) , __base) ) , memory_order_seq_cst_61 .with(|rc| *rc.borrow()) , ) } ) ) ;
} pub fn complete ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( { std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange ( LvalueRef::bind(field_ptr!(field_ptr!(this , called_) , __base) ) , true , memory_order_seq_cst_61 .with(|rc| *rc.borrow()) , ) } ) ) { ( { __cpp2rust_set_result_103 ( LvalueRef ::bind ( field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(this , f_) ) , ) } ) ;
( { std___cpp2rust_future_base::finish ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) } ) ;
} } }
#[derive(TypeTraits, CppRecord)]
#[byte_size(144)]
pub struct std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    #[offset(0)]
    #[byte_size(120)]
    pub __base: std___cpp2rust_future_state_int_,
    #[offset(120)]
    #[byte_size(16)]
    f_: std___cpp2rust_async_call_int__int__ptr__int___int_,
    #[offset(136)]
    #[byte_size(8)]
    thread_: std_thread,
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >(c"St22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiPFiiEJiEEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>() { return Some(Box::new(__p.clone())); }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
        },
        complete: |__this| {
            std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
        },
    };
}
impl Upcast<std___cpp2rust_future_state_int_>
    for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) -> Ptr<std___cpp2rust_future_state_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>
    for std___cpp2rust_future_state_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_future_state_int_>,
    ) -> Ptr<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base)))
    }
}
impl Upcast<std___cpp2rust_future_base>
    for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) -> Ptr<std___cpp2rust_future_base> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>
    for std___cpp2rust_future_base
{
    fn downcast(
        __p: Ptr<std___cpp2rust_future_base>,
    ) -> Ptr<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__, __base)))
    }
}
impl Polymorphic
    for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    fn delete_virtual(
        __p: Ptr<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        f: RvalueRef<std___cpp2rust_async_call_int__int__ptr__int___int_>,
    ) {
        let f = f.as_pointer();
        std___cpp2rust_future_state_int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).clone());
        field!(this, thread_).write(<std_thread>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
            }
        });
        {
            temporary!(__tmp_102: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_103: Value<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_101: Value<std_thread > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_101, std_thread::constructor_2_3(__tmp_101.as_pointer(), RvalueRef::bind(temporary!(__tmp_102 = Rc::new(RefCell::new(MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__ >,)>::new(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::run) ) ))) ), RvalueRef::bind(temporary!(__tmp_103 = Rc::new(RefCell::new((this ).clone()))) )) );
                assign!(*field_ptr!(this, thread_) = RvalueRef(__tmp_101))
            })
        };
    }
    fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_set_result_99(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind(field_ptr!(this, f_)),
            )
        });
        ({
            std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                field_ptr!(this, __base),
                __base
            )))
        });
    }
}
impl Destructible
    for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::__VTABLE_0));
        ({ std_thread::join(LvalueRef::bind(field_ptr!(this, thread_))) });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(152)]
pub struct std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { #[offset(0)] #[byte_size(120)] pub __base : std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(120)] #[byte_size(24)] f_ : std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ , #[offset(144)] #[byte_size(8)] thread_ : std_thread , }
impl std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(c"St22__cpp2rust_async_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEESt21__cpp2rust_async_callIS5_Z4mainE3$_0JiPKcEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)).derived_ptr::<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(offset_of_field!(std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)).derived_ptr::<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(offset_of_field!(std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)).derived_ptr::<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(offset_of_field!(std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()), ) },complete: |__this, |  { std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()), ) },}; }
impl Upcast<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ {  fn upcast(__p: Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > ) -> Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__> for std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn downcast(__p: Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(offset_of_field!(std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base))) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ {  fn upcast(__p: Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > ) -> Ptr< std___cpp2rust_future_base >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__> for std___cpp2rust_future_base {  fn downcast(__p: Ptr< std___cpp2rust_future_base > ) -> Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)).derived_ptr::<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>(offset_of_field!(std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__, __base))) } }
impl Polymorphic for std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ {  fn delete_virtual(__p: Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { pub  fn constructor_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ >, ) { let f = f.as_pointer(); std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::__VTABLE_0)); field!(this, f_).write(((*f.upgrade().deref()) ).clone() ); field!(this, thread_).write(<std_thread >::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
 } }); { temporary!(__tmp_105: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_106: Value<Ptr< std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_104: Value<std_thread > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_104, std_thread::constructor_2_4(__tmp_104.as_pointer(), RvalueRef::bind(temporary!(__tmp_105 = Rc::new(RefCell::new(MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ >,)>::new(std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::run) ) ))) ), RvalueRef::bind(temporary!(__tmp_106 = Rc::new(RefCell::new((this ).clone()))) )) ); assign!(*field_ptr!(this , thread_)  = RvalueRef(__tmp_104)) } ) } ;
} fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { __cpp2rust_set_result_100 ( LvalueRef ::bind ( field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(this , f_) ) , ) } ) ;
( { std___cpp2rust_future_base::finish ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) } ) ;
} }
impl Destructible for std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::__VTABLE_0)); ( { std_thread::join ( LvalueRef::bind(field_ptr!(this , thread_) ) , ) } ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
}  fn delete_object(this: Ptr<Self>) { Self::delete_virtual(this) } }
#[derive(TypeTraits, CppRecord)]
#[byte_size(136)]
pub struct std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___
{
    #[offset(0)]
    #[byte_size(120)]
    pub __base: std___cpp2rust_future_state_int_,
    #[offset(120)]
    #[byte_size(2)]
    f_: std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__,
    #[offset(128)]
    #[byte_size(8)]
    thread_: std_thread,
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(c"St22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()), ) },complete: |__this, |  { std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()), ) },}; }
impl Upcast<std___cpp2rust_future_state_int_> for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ {  fn upcast(__p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > ) -> Ptr< std___cpp2rust_future_state_int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___> for std___cpp2rust_future_state_int_ {  fn downcast(__p: Ptr< std___cpp2rust_future_state_int_ > ) -> Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base))) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ {  fn upcast(__p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > ) -> Ptr< std___cpp2rust_future_base >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___> for std___cpp2rust_future_base {  fn downcast(__p: Ptr< std___cpp2rust_future_base > ) -> Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___, __base))) } }
impl Polymorphic for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { pub  fn constructor_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__ >, ) { let f = f.as_pointer(); std___cpp2rust_future_state_int_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::__VTABLE_0)); field!(this, f_).write(((*f.upgrade().deref()) ).clone() ); field!(this, thread_).write(<std_thread >::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
 } }); { temporary!(__tmp_108: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_109: Value<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_107: Value<std_thread > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_107, std_thread::constructor_2_5(__tmp_107.as_pointer(), RvalueRef::bind(temporary!(__tmp_108 = Rc::new(RefCell::new(MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ >,)>::new(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::run) ) ))) ), RvalueRef::bind(temporary!(__tmp_109 = Rc::new(RefCell::new((this ).clone()))) )) ); assign!(*field_ptr!(this , thread_)  = RvalueRef(__tmp_107)) } ) } ;
} fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { __cpp2rust_set_result_101 ( LvalueRef ::bind ( field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(this , f_) ) , ) } ) ;
( { std___cpp2rust_future_base::finish ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) } ) ;
} }
impl Destructible for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::__VTABLE_0)); ( { std_thread::join ( LvalueRef::bind(field_ptr!(this , thread_) ) , ) } ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
}  fn delete_object(this: Ptr<Self>) { Self::delete_virtual(this) } }
#[derive(TypeTraits, CppRecord)]
#[byte_size(152)]
pub struct std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___
{
    #[offset(0)]
    #[byte_size(120)]
    pub __base: std___cpp2rust_future_state_long_,
    #[offset(120)]
    #[byte_size(24)]
    f_: std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__,
    #[offset(144)]
    #[byte_size(8)]
    thread_: std_thread,
}
impl std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(c"St22__cpp2rust_async_stateIlSt21__cpp2rust_async_callIlZ4mainE3$_0JEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_long_>(offset_of_field!(std___cpp2rust_future_state_long_, __base)).derived_ptr::<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(offset_of_field!(std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_long_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_long_>(offset_of_field!(std___cpp2rust_future_state_long_, __base)).derived_ptr::<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(offset_of_field!(std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_long_>(offset_of_field!(std___cpp2rust_future_state_long_, __base)).derived_ptr::<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(offset_of_field!(std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()), ) },complete: |__this, |  { std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()), ) },}; }
impl Upcast<std___cpp2rust_future_state_long_> for std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ {  fn upcast(__p: Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > ) -> Ptr< std___cpp2rust_future_state_long_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___> for std___cpp2rust_future_state_long_ {  fn downcast(__p: Ptr< std___cpp2rust_future_state_long_ > ) -> Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(offset_of_field!(std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base))) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ {  fn upcast(__p: Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > ) -> Ptr< std___cpp2rust_future_base >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___> for std___cpp2rust_future_base {  fn downcast(__p: Ptr< std___cpp2rust_future_base > ) -> Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_long_>(offset_of_field!(std___cpp2rust_future_state_long_, __base)).derived_ptr::<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>(offset_of_field!(std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___, __base))) } }
impl Polymorphic for std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { pub  fn constructor_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__ >, ) { let f = f.as_pointer(); std___cpp2rust_future_state_long_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::__VTABLE_0)); field!(this, f_).write(((*f.upgrade().deref()) ).clone() ); field!(this, thread_).write(<std_thread >::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
 } }); { temporary!(__tmp_111: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_112: Value<Ptr< std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_110: Value<std_thread > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_110, std_thread::constructor_2_9(__tmp_110.as_pointer(), RvalueRef::bind(temporary!(__tmp_111 = Rc::new(RefCell::new(MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ >,)>::new(std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::run) ) ))) ), RvalueRef::bind(temporary!(__tmp_112 = Rc::new(RefCell::new((this ).clone()))) )) ); assign!(*field_ptr!(this , thread_)  = RvalueRef(__tmp_110)) } ) } ;
} fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { __cpp2rust_set_result_103 ( LvalueRef ::bind ( field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(this , f_) ) , ) } ) ;
( { std___cpp2rust_future_base::finish ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) } ) ;
} }
impl Destructible for std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::__VTABLE_0)); ( { std_thread::join ( LvalueRef::bind(field_ptr!(this , thread_) ) , ) } ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
}  fn delete_object(this: Ptr<Self>) { Self::delete_virtual(this) } }
impl std___cpp2rust_async_call_int__int__ptr__int___int_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        _a0: TrueType,
        f: FnPtr<fn(i32) -> i32>,
        values: RvalueRef<i32>,
    ) {
        let values = values.as_pointer();
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, f_).write((f).clone());
        std_tuple_int_::constructor_3_1(field_ptr!(this, args_), RvalueRef::bind((values).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std___cpp2rust_async_call_int__int__ptr__int___int_ {
    #[offset(0)]
    #[byte_size(8)]
    f_: FnPtr<fn(i32) -> i32>,
    #[offset(8)]
    #[byte_size(4)]
    args_: std_tuple_int_,
}
impl std___cpp2rust_async_call_int__int__ptr__int___int_ {
    pub fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_async_call_int__int__ptr__int___int_::call_3_0(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices_0_>::default(),
            )
        });
    }
    fn call_3_0(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0_) -> i32 {
        let this = this.as_pointer();
        return ({
            __invoke_21(
                RvalueRef::bind(field_ptr!(this, f_)),
                RvalueRef::bind(
                    ({ get_51(LvalueRef::bind(field_ptr!(this, args_))) }).as_pointer(),
                ),
            )
        });
    }
}
impl std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ { pub  fn constructor_1_1(this: Ptr<Self>, _a0: TrueType , f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,i32 ,ParameterObject<Vec<i8> >,)> >, values_2: RvalueRef<i32 >, values_3: Ptr< i8 > , ) { let f = f.as_pointer(); let values_2 = values_2.as_pointer(); let _a0 : Value<TrueType >  = Rc::new(RefCell::new(_a0)) ;
field!(this, f_).write((*f.upgrade().deref()) .move_from() ); std_tuple_int__const_char_ptr_::constructor_3_1(field_ptr!(this, args_), RvalueRef::bind((values_2 ).clone() ), (values_3 ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(24)]
pub struct std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_
{
    #[offset(0)]
    #[byte_size(1)]
    f_: FnPtr<fn(Ptr<Vec<i8>>, i32, ParameterObject<Vec<i8>>)>,
    #[offset(8)]
    #[byte_size(16)]
    args_: std_tuple_int__const_char_ptr_,
}
impl std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_ { pub fn operator_call ( this: LvalueRef<Self> , __return: Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_::call_3_0_1 ( LvalueRef::bind(this.clone()) , __return.clone() , <std___cpp2rust_indices_0__1_ >::default() , ) } ) ;
return ;
;
} fn call_3_0_1 ( this: LvalueRef<Self> , __return: Ptr< Vec<i8> > , mut _a0 : std___cpp2rust_indices_0__1_ , ) { let this = this.as_pointer(); ( { __invoke_23 ( __return.clone() , RvalueRef ::bind ( field_ptr!(this , f_) ) , RvalueRef ::bind ( (( { get_53 ( LvalueRef ::bind ( field_ptr!(this , args_) ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (( { get_54 ( LvalueRef ::bind ( field_ptr!(this , args_) ) , ) } ) ).as_pointer() ) , ) } ) ;
return ;
;
} }
impl std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__ {
    pub fn constructor_1_1(this: Ptr<Self>, _a0: TrueType, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = f.as_pointer();
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__ {
    #[offset(0)]
    #[byte_size(1)]
    f_: FnPtr<fn() -> i32>,
    #[offset(1)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__ {
    pub fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) -> i32 {
        let this = this.as_pointer();
        return ({ __invoke_26(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
impl std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__ {
    pub fn constructor_1_1(this: Ptr<Self>, _a0: TrueType, f: RvalueRef<FnPtr<fn() -> i64>>) {
        let f = f.as_pointer();
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__ {
    #[offset(0)]
    #[byte_size(16)]
    f_: FnPtr<fn() -> i64>,
    #[offset(16)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__ {
    pub fn operator_call(this: LvalueRef<Self>) -> i64 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) -> i64 {
        let this = this.as_pointer();
        return ({ __invoke_33(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
pub fn async_104(
    __return: Ptr<std_future_int_>,
    mut policy: std_launch,
    f: FnPtr<fn(i32) -> i32>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    object!(
        call,
        std___cpp2rust_async_call_int__int__ptr__int___int_::constructor_1_1(
            TrueType,
            (f).clone(),
            RvalueRef::bind((args).clone())
        )
    );
    let state: Value<std_shared_ptr_std___cpp2rust_future_state_int__> = Rc::new(RefCell::new(
        <std_shared_ptr_std___cpp2rust_future_state_int__>::default(),
    ));
    let _dtor_state = DestroyGuard::new(&state);
    if (({ operator_bitand_96(policy, std_launch_async) }) == std_launch_async) {
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  as ZeroInitialization>::zero_init()); std___cpp2rust_async_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
        });
    } else {
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__int__ptr__int___int____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__  as ZeroInitialization>::zero_init()); std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int__int__ptr__int___int__::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
        });
    }
    {
        temporary!(__tmp_113: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_future_int_::constructor_2(
            __return.clone(),
            ParameterObject::bind(temporary!(
                __tmp_113,
                std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                    __tmp_113.as_pointer(),
                    RvalueRef::bind(state.as_pointer())
                )
            )),
        )
    };
    return;
}
pub fn async_105(
    __return: Ptr<std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut policy: std_launch,
    f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32, ParameterObject<Vec<i8>>)>>,
    args_2: RvalueRef<i32>,
    args_3: Ptr<i8>,
) {
    let f = f.as_pointer();
    let args_2 = args_2.as_pointer();
    object!(call, std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr_::constructor_1_1(TrueType , RvalueRef::bind((f ).clone() ), RvalueRef::bind((args_2 ).clone() ), (args_3 ).clone() ));
    let state : Value<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() )) ;
    let _dtor_state = DestroyGuard::new(&state);
    if (({ operator_bitand_96(policy, std_launch_async) }) == std_launch_async) {
        ({
            std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::reset_26_class_std___cpp2rust_async_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  as ZeroInitialization>::zero_init()); std___cpp2rust_async_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
        });
    } else {
        ({
            std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::reset_26_class_std___cpp2rust_deferred_state_class_std_basic_string_char___class_std___cpp2rust_async_call_class_std_basic_string_char___class__lambda_at_std_future_cpp_20_7___int__const_char_ptr____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__  as ZeroInitialization>::zero_init()); std___cpp2rust_deferred_state_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_async_call_std_basic_string_char__std_char_traits_char___std_allocator_char_____lambda_at_std_future_cpp_20_7___int__const_char_ptr__::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
        });
    }
    {
        temporary!(__tmp_114: Value<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(__return.clone(), ParameterObject::bind(temporary!(__tmp_114, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(__tmp_114.as_pointer(), RvalueRef::bind(state .as_pointer() )) )) )
    };
    return;
}
pub fn async_106(
    __return: Ptr<std_future_long_>,
    mut policy: std_launch,
    f: RvalueRef<FnPtr<fn() -> i64>>,
) {
    let f = f.as_pointer();
    object!(
        call,
        std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49__::constructor_1_1(
            TrueType,
            RvalueRef::bind((f).clone())
        )
    );
    let state: Value<std_shared_ptr_std___cpp2rust_future_state_long__> = Rc::new(RefCell::new(
        <std_shared_ptr_std___cpp2rust_future_state_long__>::default(),
    ));
    let _dtor_state = DestroyGuard::new(&state);
    if (({ operator_bitand_96(policy, std_launch_async) }) == std_launch_async) {
        ({
            std_shared_ptr_std___cpp2rust_future_state_long__::reset_26_class_std___cpp2rust_async_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  as ZeroInitialization>::zero_init()); std___cpp2rust_async_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
        });
    } else {
        ({
            std_shared_ptr_std___cpp2rust_future_state_long__::reset_26_class_std___cpp2rust_deferred_state_long__class_std___cpp2rust_async_call_long__class__lambda_at_std_future_cpp_101_49_____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___  as ZeroInitialization>::zero_init()); std___cpp2rust_deferred_state_long__std___cpp2rust_async_call_long___lambda_at_std_future_cpp_101_49___::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
        });
    }
    {
        temporary!(__tmp_115: Value<std_shared_ptr_std___cpp2rust_future_state_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_future_long_::constructor_2(
            __return.clone(),
            ParameterObject::bind(temporary!(
                __tmp_115,
                std_shared_ptr_std___cpp2rust_future_state_long__::constructor_12(
                    __tmp_115.as_pointer(),
                    RvalueRef::bind(state.as_pointer())
                )
            )),
        )
    };
    return;
}
pub fn async_107(
    __return: Ptr<std_future_int_>,
    mut policy: std_launch,
    f: RvalueRef<FnPtr<fn() -> i32>>,
) {
    let f = f.as_pointer();
    object!(
        call,
        std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23__::constructor_1_1(
            TrueType,
            RvalueRef::bind((f).clone())
        )
    );
    let state: Value<std_shared_ptr_std___cpp2rust_future_state_int__> = Rc::new(RefCell::new(
        <std_shared_ptr_std___cpp2rust_future_state_int__>::default(),
    ));
    let _dtor_state = DestroyGuard::new(&state);
    if (({ operator_bitand_96(policy, std_launch_async) }) == std_launch_async) {
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  as ZeroInitialization>::zero_init()); std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
        });
    } else {
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_std_future_cpp_30_23_____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___  as ZeroInitialization>::zero_init()); std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_std_future_cpp_30_23___::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
        });
    }
    {
        temporary!(__tmp_116: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_future_int_::constructor_2(
            __return.clone(),
            ParameterObject::bind(temporary!(
                __tmp_116,
                std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                    __tmp_116.as_pointer(),
                    RvalueRef::bind(state.as_pointer())
                )
            )),
        )
    };
    return;
}
pub fn async_108(__return: Ptr<std_future_int_>, f: RvalueRef<FnPtr<fn() -> i32>>) {
    let f = f.as_pointer();
    ({
        async_107(
            __return.clone(),
            ({ operator_bitor_97(std_launch_async, std_launch_deferred) }),
            RvalueRef::bind((f).clone()),
        )
    });
    return;
}
libcc2rs::shared_static!(
    static category_95: Value<std___cpp2rust_future_category> = {
        let __static: Value<std___cpp2rust_future_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_future_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_future_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_95.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(96)]
pub struct std_latch {
    #[offset(0)]
    #[byte_size(40)]
    mutex_: std_mutex,
    #[offset(40)]
    #[byte_size(48)]
    cond_: std_condition_variable,
    #[offset(88)]
    count_: isize,
}
impl std_latch {
    pub fn max() -> isize {
        return (9223372036854775807_i64 as isize);
    }
    pub fn constructor_1(this: Ptr<Self>, mut expected: isize) {
        std_mutex::constructor_1(field_ptr!(this, mutex_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
            }
        });
        std_condition_variable::constructor_1(field_ptr!(this, cond_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cond_)));
            }
        });
        field!(this, count_).write(expected);
    }
    pub fn count_down(this: LvalueRef<Self>, mut n: isize) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        {
            field!(this, count_).with_mut(|__v| *__v = *__v - n)
        };
        if (this.with(|__s| __s.count_) == 0_isize) {
            ({ std_condition_variable::notify_all(LvalueRef::bind(field_ptr!(this, cond_))) });
        }
    }
    pub fn try_wait(this: LvalueRef<Const<Self>>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        return (this.with(|__s| __s.count_) == 0_isize);
    }
    pub fn wait(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        'loop_: while (this.with(|__s| __s.count_) != 0_isize) {
            ({
                std_condition_variable::wait(
                    LvalueRef::bind(field_ptr!(this, cond_)),
                    LvalueRef::bind(lock.as_pointer()),
                )
            });
        }
    }
    pub fn arrive_and_wait(this: LvalueRef<Self>, mut n: isize) {
        let this = this.as_pointer();
        ({ std_latch::count_down(LvalueRef::bind(this.clone()), n) });
        ({ std_latch::wait(LvalueRef::bind(this.clone())) });
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(96)]
pub struct std_counting_semaphore_1_ {
    #[offset(0)]
    #[byte_size(40)]
    mutex_: std_mutex,
    #[offset(40)]
    #[byte_size(48)]
    cond_: std_condition_variable,
    #[offset(88)]
    count_: isize,
}
impl std_counting_semaphore_1_ {
    pub fn constructor_1(this: Ptr<Self>, mut desired: isize) {
        std_mutex::constructor_1(field_ptr!(this, mutex_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
            }
        });
        std_condition_variable::constructor_1(field_ptr!(this, cond_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cond_)));
            }
        });
        field!(this, count_).write(desired);
    }
    pub fn try_acquire_for_8_long_struct_std_ratio_1__1000_(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) -> bool {
        let this = this.as_pointer();
        let time = time.const_cast();
        return {
            temporary!(__tmp_117: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_117 = Rc::new(RefCell::new(
                        ({ __cpp2rust_deadline_85(LvalueRef::bind((time).clone()),) })
                    ))
                );
                std_counting_semaphore_1_::try_acquire_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( __tmp_117.as_pointer() ) , )
            })
        };
    }
    pub fn try_acquire_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> bool {
        let this = this.as_pointer();
        let time = time.const_cast();
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        'loop_: while (this.with(|__s| __s.count_) == 0_isize) {
            if (({
                std_condition_variable::wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(field_ptr!(this , cond_) ) , LvalueRef ::bind ( lock .as_pointer() ) , LvalueRef ::bind ( (time ).clone() ) , )
            }) == std_cv_status_timeout)
                && (this.with(|__s| __s.count_) == 0_isize)
            {
                return false;
            }
        }
        field!(this, count_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return true;
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(96)]
pub struct std_counting_semaphore_4_ {
    #[offset(0)]
    #[byte_size(40)]
    mutex_: std_mutex,
    #[offset(40)]
    #[byte_size(48)]
    cond_: std_condition_variable,
    #[offset(88)]
    count_: isize,
}
impl std_counting_semaphore_4_ {
    pub fn constructor_1(this: Ptr<Self>, mut desired: isize) {
        std_mutex::constructor_1(field_ptr!(this, mutex_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
            }
        });
        std_condition_variable::constructor_1(field_ptr!(this, cond_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cond_)));
            }
        });
        field!(this, count_).write(desired);
    }
    pub fn release(this: LvalueRef<Self>, mut n: isize) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        {
            field!(this, count_).with_mut(|__v| *__v = *__v + n)
        };
        ({ std_condition_variable::notify_all(LvalueRef::bind(field_ptr!(this, cond_))) });
    }
    pub fn acquire(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        'loop_: while (this.with(|__s| __s.count_) == 0_isize) {
            ({
                std_condition_variable::wait(
                    LvalueRef::bind(field_ptr!(this, cond_)),
                    LvalueRef::bind(lock.as_pointer()),
                )
            });
        }
        field!(this, count_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn try_acquire(this: LvalueRef<Self>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if (this.with(|__s| __s.count_) == 0_isize) {
            return false;
        }
        field!(this, count_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return true;
    }
}
pub fn fib_109(mut n: i32) -> i32 {
    return if (n < 2) {
        n
    } else {
        (({ fib_109((n - 1)) }) + ({ fib_109((n - 2)) }))
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(f, (std_future_int_), |f| {
        temporary!(__tmp_118: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_118 = Rc::new(RefCell::new(10)));
            async_104(
                f.clone(),
                std_launch_async,
                FnPtr::<fn(i32) -> i32>::new(fib_109),
                RvalueRef::bind(__tmp_118.as_pointer()),
            )
        })
    });
    object!(
        g,
        (std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___),
        |g| {
            temporary!(__tmp_119: Value<FnPtr<fn(Ptr< Vec<i8> > ,i32 ,ParameterObject<Vec<i8> >,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_121: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_119 = Rc::new(RefCell::new(FnPtr::<
                        fn(Ptr<Vec<i8>>, i32, ParameterObject<Vec<i8>>),
                    >::new(
                        |__return: Ptr<Vec<i8>>, mut a: i32, s: ParameterObject<Vec<i8>>| {
                            {
                                let s = s.as_pointer();
                                __return .write ( { temporary!(__tmp_120: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = ({ ((*s.upgrade().deref()) ).clone() }); __s.append_chars(((*temporary!(__tmp_120 = Rc::new(RefCell::new((a ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) ).chars()); __s} } ) ;
                                return;
                            }
                        }
                    )))
                );
                temporary!(__tmp_121 = Rc::new(RefCell::new(4)));
                async_105(
                    g.clone(),
                    std_launch_deferred,
                    RvalueRef::bind(__tmp_119.as_pointer()),
                    RvalueRef::bind(__tmp_121.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"x"),
                )
            })
        }
    );
    {
        temporary!(__tmp_127: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_126: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    match (
                        {
                            {
                                let mut __tmp_124 =
                                    { ({ std_future_int_::get(LvalueRef::bind(f.as_pointer())) }) };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_124)));
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                libcc2rs::cout()
                            }
                        },
                        {
                            (({
                                temporary!(
                                    __tmp_126,
                                    std_chrono_duration_long__std_ratio_1__1__::constructor_3_2(
                                        __tmp_126.as_pointer(),
                                        LvalueRef::bind(temporary!(
                                            __tmp_127 = Rc::new(RefCell::new(0))
                                        ))
                                    )
                                );
                                std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::wait_for_3_long_struct_std_ratio_1_ ( LvalueRef::bind(field_ptr!(g .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_126.as_pointer() ) , )
                            }) == std_future_status_deferred)
                        },
                    ) {
                        (__tmp_123, mut __tmp_125) => {
                            __tmp_123.with_mut(|__v: &mut Stream| __v.put((__tmp_125)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                        libcc2rs::cout()
                    }
                },
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(g .as_pointer() ) , __v.as_pointer() , )
                        });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_122, mut __tmp_128) => {
                    __tmp_122.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_128))));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(p, std_promise_int_::constructor_1());
    object!(pf, (std_future_int_), |pf| ({
        std___cpp2rust_promise_int_::get_future(
            LvalueRef::bind(field_ptr!(p.as_pointer(), __base)),
            pf.clone(),
        )
    }));
    object!(t, (std_thread), |t| {
        temporary!(__tmp_129: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_thread::constructor_2_1(
            t.clone(),
            RvalueRef::bind(temporary!(
                __tmp_129 = Rc::new(RefCell::new(lambda!(
                    {
                        let p: Ptr<std_promise_int_> = p.as_pointer();
                    },
                    || {
                        {
                            temporary!(__tmp_130: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            ({
                                temporary!(__tmp_130 = Rc::new(RefCell::new(5)));
                                std_promise_int_::set_value_8(
                                    LvalueRef::bind((p).clone()),
                                    RvalueRef::bind(__tmp_130.as_pointer()),
                                )
                            })
                        };
                    }
                )))
            )),
        )
    });
    {
        match (
            {
                let mut __tmp_132 =
                    { ({ std_future_int_::get(LvalueRef::bind(pf.as_pointer())) }) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_132)));
                libcc2rs::cout()
            },
            {
                ({
                    std___cpp2rust_future_int_::valid(LvalueRef::bind(field_ptr!(
                        pf.as_pointer(),
                        __base
                    )))
                })
            },
        ) {
            (__tmp_131, mut __tmp_133) => {
                __tmp_131.with_mut(|__v: &mut Stream| __v.put((__tmp_133)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    ({ std_thread::join(LvalueRef::bind(t.as_pointer())) });
    object!(e, (std_future_int_), |e| {
        temporary!(__tmp_134: Value<FnPtr<fn() -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_134 = Rc::new(RefCell::new(FnPtr::<fn() -> i32>::new(|| -> i32 {
                    {
                        ::libcc2rs::throw(
                            {
                                let __p = Ptr::alloc(
                                    <std_runtime_error as ZeroInitialization>::zero_init(),
                                );
                                std_runtime_error::constructor_2(
                                    __p.clone(),
                                    Ptr::<i8>::from_string_literal(b"oops"),
                                );
                                __p
                            },
                            "std::runtime_error",
                            [
                                ("St13runtime_error", |__p| Box::new(__p)),
                                ("St9exception", |__p| {
                                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                                }),
                            ],
                        );
                        panic!("ub: non-void function does not return a value")
                    }
                })))
            );
            async_108(e.clone(), RvalueRef::bind(__tmp_134.as_pointer()))
        })
    });
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        ({ std_future_int_::get(LvalueRef::bind(e.as_pointer())) });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let x: Ptr<std_exception> = (__thrown).clone();
                {
                    {
                        let mut __tmp_135 =
                            { ({ std_exception::what_virtual(LvalueRef::bind((x).clone())) }) };
                        let __bytes = (__tmp_135).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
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
    object!(task, (std_packaged_task_int__int__int__), |task| {
        temporary!(__tmp_136: Value<FnPtr<fn(i32 ,i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_packaged_task_int__int__int__::constructor_2_1(
            task.clone(),
            RvalueRef::bind(temporary!(
                __tmp_136 = Rc::new(RefCell::new(FnPtr::<fn(i32, i32) -> i32>::new(
                    |mut a: i32, mut b: i32| -> i32 {
                        {
                            return (a * b);
                        }
                    }
                )))
            )),
        )
    });
    object!(tf, (std_future_int_), |tf| ({
        std_packaged_task_int__int__int__::get_future(
            LvalueRef::bind(task.as_pointer()),
            tf.clone(),
        )
    }));
    object!(tt, (std_thread), |tt| {
        temporary!(__tmp_137: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_138: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_thread::constructor_2_2(
            tt.clone(),
            RvalueRef::bind(task.as_pointer()),
            RvalueRef::bind(temporary!(__tmp_137 = Rc::new(RefCell::new(6)))),
            RvalueRef::bind(temporary!(__tmp_138 = Rc::new(RefCell::new(7)))),
        )
    });
    ({ std_thread::join(LvalueRef::bind(tt.as_pointer())) });
    {
        {
            let mut __tmp_139 = { ({ std_future_int_::get(LvalueRef::bind(tf.as_pointer())) }) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_139)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let broken: Value<std_future_int_> = Rc::new(RefCell::new(<std_future_int_>::default()));
    let _dtor_broken = DestroyGuard::new(&broken);
    {
        object!(q, std_promise_int_::constructor_1());
        {
            temporary!(__tmp_140: Value<std_future_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_140,
                    ({
                        std___cpp2rust_promise_int_::get_future(
                            LvalueRef::bind(field_ptr!(q.as_pointer(), __base)),
                            __tmp_140.as_pointer(),
                        )
                    })
                );
                assign!(broken = RvalueRef(__tmp_140))
            })
        };
    }
    match ::libcc2rs::catch::<()>(&["St12future_error"], || {
        ({ std_future_int_::get(LvalueRef::bind(broken.as_pointer())) });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_future_error>>("St12future_error") {
                let x: Ptr<std_future_error> = (__thrown).clone();
                {
                    temporary!(__tmp_144: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        match (
                            {
                                {
                                    let mut __tmp_142 = {
                                        ({
                                            std_logic_error::what_virtual(LvalueRef::bind(
                                                field_ptr!(x, __base),
                                            ))
                                        })
                                    };
                                    let __bytes = (__tmp_142).to_c_u8_bytes();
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
                                        __tmp_144,
                                        std_error_code::constructor_3_1(
                                            __tmp_144.as_pointer(),
                                            std_future_errc_broken_promise
                                        )
                                    );
                                    operator_eq_67(
                                        LvalueRef::bind(
                                            ({
                                                std_future_error::code(LvalueRef::bind((x).clone()))
                                            })
                                            .const_cast(),
                                        ),
                                        LvalueRef::bind(__tmp_144.as_pointer()),
                                    )
                                })
                            },
                        ) {
                            (__tmp_141, mut __tmp_143) => {
                                __tmp_141.with_mut(|__v: &mut Stream| __v.put((__tmp_143)));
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
    object!(v, std_promise_void_::constructor_1());
    object!(sf, (std_shared_future_void_), |sf| {
        temporary!(__tmp_145: Value<std_future_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_future_void_::share(
                LvalueRef::bind(temporary!(
                    __tmp_145,
                    ({
                        std___cpp2rust_promise_void_::get_future(
                            LvalueRef::bind(field_ptr!(v.as_pointer(), __base)),
                            __tmp_145.as_pointer(),
                        )
                    })
                )),
                sf.clone(),
            )
        })
    });
    object!(done, std_latch::constructor_1(3_isize));
    object!(n, std_atomic_int_::constructor_2(0));
    object!(mut js, (CxxVector<std_jthread>), |js| CxxVector::construct(
        (js),
        ()
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                {
                    temporary!(__tmp_146: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::emplace_back(
                        (&mut js),
                        (<RvalueRef<FnPtr<fn()>>>::bind(temporary!(
                            __tmp_146 = Rc::new(RefCell::new(lambda!(
                                {
                                    #[copy_constructor(std_shared_future_void_::constructor_4)]
                                    #[move_constructor(std_shared_future_void_::constructor_5)]
                                    let sf: Value<
                                        std_shared_future_void_,
                                    > = Rc::new(RefCell::new({
                                        let __v: Value<std_shared_future_void_> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        std_shared_future_void_::constructor_4(
                                            __v.as_pointer(),
                                            LvalueRef::bind(sf.as_pointer()),
                                        );
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }));
                                    let n: Ptr<std_atomic_int_> = n.as_pointer();
                                    let done: Ptr<std_latch> = done.as_pointer();
                                },
                                || {
                                    ({
                                        std___cpp2rust_future_void_::wait(LvalueRef::bind(
                                            field_ptr!(sf.as_pointer(), __base),
                                        ))
                                    });
                                    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ :: operator_add_assign ( LvalueRef::bind(field_ptr!(n , __base) ) , 1 , ) ;
                                    ({
                                        std_latch::count_down(
                                            LvalueRef::bind((done).clone()),
                                            1_isize,
                                        )
                                    });
                                }
                            )))
                        )),),
                    )
                };
            }
            i.postfix_inc();
        }
    }
    ({ std_promise_void_::set_value(LvalueRef::bind(v.as_pointer())) });
    ({ std_latch::wait(LvalueRef::bind(done.as_pointer())) });
    {
        {
            let mut __tmp_147 = {
                ({
                    std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::to_i32(
                        LvalueRef::bind(field_ptr!(field_ptr!(n.as_pointer(), __base), __base)),
                    )
                })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_147)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    CxxVector::clear((&mut js));
    let phases: Value<i32> = Rc::new(RefCell::new(0));
    object!(
        b,
        std_barrier__lambda_at_std_future_cpp_68_21__::constructor_1(
            3_isize,
            lambda!(
                {
                    let phases: Ptr<i32> = phases.as_pointer();
                },
                || {
                    phases.with_mut(|__v| __v.postfix_inc());
                }
            )
        )
    );
    {
        object!(mut k, (CxxVector<std_jthread>), |k| CxxVector::construct(
            (k),
            ()
        ));
        {
            let mut i: i32 = 0;
            'loop_: while (i < 3) {
                'for_body: {
                    CxxVector::emplace_back((&mut k ), (<RvalueRef<FnPtr<fn()> >>::bind((Rc::new(RefCell::new(lambda! ( { let b : Ptr< std_barrier__lambda_at_std_future_cpp_68_21__ > = b .as_pointer() ;
} , | | { { let mut j : i32 = 0 ;
;
;
'loop_: while ( j < 4 ) { 'for_body: { ( { std_barrier__lambda_at_std_future_cpp_68_21__::arrive_and_wait ( LvalueRef::bind((b ).clone()) , ) } ) ;
} j . postfix_inc () ;
} } } ) ))).as_pointer() ),OverloadMarker::<1>,)) ;
                }
                i.postfix_inc();
            }
        }
    }
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(({ (*phases.borrow()) })));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(s, std_counting_semaphore_4_::constructor_1(2_isize));
    ({ std_counting_semaphore_4_::acquire(LvalueRef::bind(s.as_pointer())) });
    {
        match (
            {
                let mut __tmp_149 = {
                    ({ std_counting_semaphore_4_::try_acquire(LvalueRef::bind(s.as_pointer())) })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_149)));
                libcc2rs::cout()
            },
            { ({ std_counting_semaphore_4_::try_acquire(LvalueRef::bind(s.as_pointer())) }) },
        ) {
            (__tmp_148, mut __tmp_150) => {
                __tmp_148.with_mut(|__v: &mut Stream| __v.put((__tmp_150)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    ({ std_counting_semaphore_4_::release(LvalueRef::bind(s.as_pointer()), 2_isize) });
    object!(bs, std_counting_semaphore_1_::constructor_1(0_isize));
    {
        temporary!(__tmp_153: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_152: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_151 = {
                    ({
                        temporary!(
                            __tmp_152,
                            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_2(
                                __tmp_152.as_pointer(),
                                LvalueRef::bind(temporary!(__tmp_153 = Rc::new(RefCell::new(2))))
                            )
                        );
                        std_counting_semaphore_1_::try_acquire_for_8_long_struct_std_ratio_1__1000_(
                            LvalueRef::bind(bs.as_pointer()),
                            LvalueRef::bind(__tmp_152.as_pointer()),
                        )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_151)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(loops, std_atomic_int_::constructor_2(0));
    {
        object!(j, (std_jthread), |j| {
            temporary!(__tmp_154: Value<FnPtr<fn(ParameterObject<std_stop_token >,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_jthread::constructor_2_3(
                j.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_154 = Rc::new(RefCell::new(lambda!(
                        {
                            let loops: Ptr<std_atomic_int_> = loops.as_pointer();
                        },
                        |st: ParameterObject<std_stop_token>| {
                            let st = st.as_pointer();
                            object!(
                                cb,
                                (std_stop_callback__lambda_at_std_future_cpp_87_33__),
                                |cb| {
                                    temporary!(__tmp_155: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    std_stop_callback__lambda_at_std_future_cpp_87_33__::constructor_1_1(cb.clone(), LvalueRef::bind((st ).clone() ), RvalueRef::bind(temporary!(__tmp_155 = Rc::new(RefCell::new(FnPtr::<fn()>::new ( | | { { {let __bytes = (Ptr::<i8 >::from_string_literal(b"stop\n" ) ).to_c_u8_bytes(); libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));} ;
} } ) ))) ))
                                }
                            );
                            'loop_: while !({
                                std_stop_token::stop_requested(LvalueRef::bind((st).clone()))
                            }) {
                                std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ :: operator_post_inc_8 ( LvalueRef::bind(field_ptr!(loops , __base) ) , 0 , ) ;
                                ({ yield_92() });
                            }
                        }
                    )))
                )),
            )
        });
        'loop_: while (({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::to_i32(
                LvalueRef::bind(field_ptr!(field_ptr!(loops.as_pointer(), __base), __base)),
            )
        }) < 3)
        {
            ({ yield_92() });
        }
    }
    {
        {
            let mut __tmp_156 = {
                (({
                    std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::to_i32(
                        LvalueRef::bind(field_ptr!(field_ptr!(loops.as_pointer(), __base), __base)),
                    )
                }) >= 3)
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_156)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(data, (CxxVector<i32>), |data| CxxVector::construct(
        (data.clone()),
        ((1000_usize),)
    ));
    {
        temporary!(__tmp_157: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_158: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_157 = Rc::new(RefCell::new((*data.borrow()).begin())));
            temporary!(__tmp_158 = Rc::new(RefCell::new((*data.borrow()).end())));
            iota_110(
                ParameterObject::bind(__tmp_157.as_pointer()),
                ParameterObject::bind(__tmp_158.as_pointer()),
                1,
            )
        })
    };
    object!(mut fs, (CxxVector<std_future_long_>), |fs| {
        CxxVector::construct((fs), ())
    });
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 4) {
            'for_body: {
                {
                    temporary!(__tmp_160: Value<FnPtr<fn() -> i64 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_159: Value<std_future_long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back((&mut fs ), (temporary!(__tmp_159, ( { temporary!(__tmp_160 = Rc::new(RefCell::new(lambda! ( { let data : Ptr< CxxVector<i32> > = data .as_pointer() ;
let i : Value<i32 > = Rc::new(RefCell::new((*i.borrow()) )) ;
} , | | -> i64 { return { temporary!(__tmp_162: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_161: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_164: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_163: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_161, {let __n: Value<isize> = Rc::new(RefCell::new(({ ( ( ( (*i.borrow()) * 250 ) ) as isize )  }))); Addition::addition((__tmp_161.as_pointer()), (temporary!(__tmp_162 = Rc::new(RefCell::new(((*data.upgrade().deref()) ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} ); temporary!(__tmp_163, {let __n: Value<isize> = Rc::new(RefCell::new(({ ( ( ( ( ( (*i.borrow()) + 1 ) ) * 250 ) ) as isize )  }))); Addition::addition((__tmp_163.as_pointer()), (temporary!(__tmp_164 = Rc::new(RefCell::new(((*data.upgrade().deref()) ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} ); accumulate_111 ( ParameterObject::bind(__tmp_161.as_pointer()) , ParameterObject::bind(__tmp_163.as_pointer()) , 0_i64 , ) } ) } ;
} ) ))); async_106 ( __tmp_159.as_pointer() , std_launch_async , RvalueRef ::bind ( __tmp_160.as_pointer() ) , ) } ) )).bind_rvalue())
                };
            }
            (*i.borrow_mut()).postfix_inc();
        }
    }
    let mut sum: i64 = 0_i64;
    {
        let __begin1: Value<RandomAccessIterator<std_future_long_>> =
            Rc::new(RefCell::new((fs).begin()));
        let __end1: Value<RandomAccessIterator<std_future_long_>> =
            Rc::new(RefCell::new((fs).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<std_future_long_> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            sum += ({ std_future_long_::get(LvalueRef::bind((x).clone())) });
        }
    }
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((sum)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let r: Value<i32> = Rc::new(RefCell::new(3));
    object!(rp, std_promise_int_ref_::constructor_1());
    ({
        std_promise_int_ref_::set_value(
            LvalueRef::bind(rp.as_pointer()),
            LvalueRef::bind(r.as_pointer()),
        )
    });
    {
        temporary!(__tmp_165: Value<std_future_int_ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_future_int_ref_::get(LvalueRef::bind(temporary!(
                __tmp_165,
                ({
                    std___cpp2rust_promise_int_ref_::get_future(
                        LvalueRef::bind(field_ptr!(rp.as_pointer(), __base)),
                        __tmp_165.as_pointer(),
                    )
                })
            )))
        })
        .as_pointer()
        .write(9)
    };
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(({ (*r.borrow()) })));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub fn accumulate_111(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i64,
) -> i64 {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            init = (init
                + (((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()) as i64));
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return init;
}
pub fn iota_110(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut value: i32,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(value);
            value.prefix_inc();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn make_exception_ptr_98(object: ParameterObject<std_future_error>) -> ExceptionPtr {
    let object = object.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                std_future_error::constructor_3(__p.clone(), LvalueRef::bind((object).clone()));
                __p
            },
            "std::future_error",
            [
                ("St12future_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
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
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<FnPtr<fn()>>,), OrphanRuleMarker>
    for std_jthread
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
            std_jthread::constructor_2_1(__p.clone(), RvalueRef::bind((args).clone()));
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
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<FnPtr<fn()>>, OverloadMarker<1>),
    ) {
        let (args, _) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            std_jthread::constructor_2_2(__p.clone(), RvalueRef::bind((args).clone()));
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
impl Constructor<(RvalueRef<Self>,)> for std_jthread {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_jthread::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_future_long_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_future_long_::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
libcc2rs::foreign_struct!(__pthread_cond_s);
libcc2rs::foreign_struct!(__atomic_wide_counter);
libcc2rs::foreign_struct!(anon_36);
impl MoveAssignable for std_future_int_ref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_future_int_ref_::move_assign is never defined")
    }
}
impl MoveAssignable for std_future_long_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_future_long_::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_promise_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_promise_int_::move_assign is never defined")
    }
}
impl MoveAssignable for std_promise_int_ref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_promise_int_ref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__const_char_ptr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__const_char_ptr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__const_char_ptr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__const_char_ptr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::copy_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_stop_token_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_stop_token_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std_stop_token_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_stop_token_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_mutex_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_long__std_default_delete_long__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_long__std_default_delete_long__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std___cpp2rust_task_int__int__int___std_default_delete_std___cpp2rust_task_int__int__int___::move_assign is never defined") } }
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = is_steady_15.with(|_| ());
    let _ = is_steady_16.with(|_| ());
    let _ = memory_order_seq_cst_61.with(|_| ());
    let _ = nostopstate_93.with(|_| ());
}
