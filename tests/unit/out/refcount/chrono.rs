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
        return {
            temporary!(__tmp_1: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_1 =
                            Rc::new(RefCell::new(({ std_chrono_duration_values_long_::zero() })))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_1__1000000__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_2: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(( { duration_cast_1 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_4: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(( { duration_cast_2 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_60__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_3600__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
}
impl std_chrono_duration_double__std_ratio_1__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<f64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as f64));
    }
}
impl std_chrono_duration_double__std_ratio_1__1__ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_5: Value<std_chrono_duration_double__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_double__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(( { duration_cast_3 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_double__std_ratio_1__1__ {
    #[offset(0)]
    count_: f64,
}
impl std_chrono_duration_double__std_ratio_1__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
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
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return this .with(|__s| __s . since_epoch_ ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
pub fn duration_cast_4(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_6: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_6 = Rc::new(RefCell::new(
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
pub fn duration_cast_1(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_8: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_8 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_1__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((1000 as i64) as i64) })
                        } else {
                            if ((1000 as i64) == 1_i64) {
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
                                    } * { ((1000 as i64) as i64) })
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
pub fn duration_cast_5(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_9: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_9 = Rc::new(RefCell::new(
                        (if ((1000 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_1__1000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((1 as i64) as i64) })
                        } else {
                            if ((1 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_1__1000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1000 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1000__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((1 as i64) as i64) })
                                } / { ((1000 as i64) as i64) })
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
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_double__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_10: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_double__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_double__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_10 = Rc::new(RefCell::new(
                        (if ((1000 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_1__1000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as f64)
                            } * { ((1 as i64) as f64) })
                        } else {
                            if ((1 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_1__1000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as f64)
                                } / { ((1000 as i64) as f64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1000__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as f64)
                                    } * { ((1 as i64) as f64) })
                                } / { ((1000 as i64) as f64) })
                            }
                        } as f64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_6(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_11: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_11 = Rc::new(RefCell::new(
                        (if ((1000 as i64) == 1_i64) {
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
                                } / { ((1000 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind((d ).clone()) , )
                                        }) as i64)
                                    } * { ((1 as i64) as i64) })
                                } / { ((1000 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_7(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_3600__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_12: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_3600__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_12 = Rc::new(RefCell::new(
                        (if ((3600000000000 as i64) == 1_i64) {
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
                                } / { ((3600000000000 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind((d ).clone()) , )
                                        }) as i64)
                                    } * { ((1 as i64) as i64) })
                                } / { ((3600000000000 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_2(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_13: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_13 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((60 as i64) as i64) })
                        } else {
                            if ((60 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_3600__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_3600__1__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((60 as i64) as i64) })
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
pub fn duration_cast_8(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_14: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_14 = Rc::new(RefCell::new(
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
impl std_chrono_duration_long__std_ratio_1__1000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_3600__1__ {}
impl std_chrono_duration_double__std_ratio_1__1__ {}
impl std_chrono_duration_double__std_ratio_1__1__ {}
pub fn operator_add_9(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_16: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_15 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_16, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(__tmp_16.as_pointer(), LvalueRef::bind((a ).clone() )) )) , )
                            })
                        } + {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_17 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_sub_10(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_19: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_18 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_19 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } - {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_20 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_div_11(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> i64 {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_21: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            ({
                std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(temporary!(
                    __tmp_21,
                    std_chrono_duration_long__std_ratio_60__1__::constructor_4_2(
                        __tmp_21.as_pointer(),
                        LvalueRef::bind((a).clone())
                    )
                )))
            })
        } / {
            ({
                std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(temporary!(
                    __tmp_22 = Rc::new(RefCell::new(b.read()))
                )))
            })
        })
    };
}
pub fn operator_lt_12(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_23: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            ({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_23,
                    std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                        __tmp_23.as_pointer(),
                        LvalueRef::bind((a).clone())
                    )
                )))
            })
        } < {
            ({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_24 = Rc::new(RefCell::new(b.read()))
                )))
            })
        })
    };
}
pub fn operator_lt_13(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_25: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            ({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_25 = Rc::new(RefCell::new(a.read()))
                )))
            })
        } < {
            ({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_26 = Rc::new(RefCell::new(b.read()))
                )))
            })
        })
    };
}
pub fn operator_gt_14(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ operator_lt_12(LvalueRef::bind((b).clone()), LvalueRef::bind((a).clone())) });
}
pub fn operator_le_15(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_lt_13(LvalueRef::bind((b).clone()), LvalueRef::bind((a).clone())) });
}
pub fn operator_sub_16(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_27: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_27 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            temporary!(
                __tmp_28 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_sub_10(
                LvalueRef::bind(__tmp_27.as_pointer()),
                LvalueRef::bind(__tmp_28.as_pointer()),
            )
        })
    };
}
pub fn __read_clock_17(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let time: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_29 = { (time.as_pointer()) };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw((id))) {
            Ok(__ts) => {
                (__tmp_29).with_mut(|__t| {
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
        temporary!(__tmp_30: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_30 = Rc::new(RefCell::new(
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
    pub static is_steady_18: Value<bool> = Rc::new(RefCell::new(false));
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
            temporary!(__tmp_31: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(( { __read_clock_17 ( libc::CLOCK_REALTIME , ) } ) ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t = t.const_cast();
        return {
            temporary!(__tmp_33: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_32: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_32 = Rc::new(RefCell::new(
                        ({
                            temporary!(
                                __tmp_33 = Rc::new(RefCell::new(
                                    ({
                                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , )
                                    })
                                ))
                            );
                            duration_cast_4(LvalueRef::bind(__tmp_33.as_pointer()))
                        })
                    ))
                )))
            }) as ::libc::time_t)
        };
    }    pub fn from_time_t ( t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let t: Value<::libc::time_t> = Rc::new(RefCell::new(t));
        return {
            temporary!(__tmp_35: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_34: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_34, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_34.as_pointer(), LvalueRef::bind(temporary!(__tmp_35, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_35.as_pointer(), LvalueRef::bind((t .as_pointer() ).reinterpret_cast::<i64 >() )) ) )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
libcc2rs::shared_static!(
    pub static is_steady_19: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_steady_clock {}
impl std_chrono_steady_clock {
    pub fn now ( ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_36: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_36 = Rc::new(RefCell::new(( { __read_clock_17 ( libc::CLOCK_MONOTONIC , ) } ) ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
pub fn operator_literal_h_20(mut n: u64) -> std_chrono_duration_long__std_ratio_3600__1__ {
    return {
        temporary!(__tmp_37: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_3600__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_37 = Rc::new(RefCell::new((n as i64))))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_literal_min_21(mut n: u64) -> std_chrono_duration_long__std_ratio_60__1__ {
    return {
        temporary!(__tmp_38: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_38 = Rc::new(RefCell::new((n as i64))))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_literal_s_22(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1__ {
    return {
        temporary!(__tmp_39: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new((n as i64))))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_literal_ms_23(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1000__ {
    return {
        temporary!(__tmp_40: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_40 = Rc::new(RefCell::new((n as i64))))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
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
pub fn sleep_for_24(time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>) {
    let time = time.const_cast();
    if {
        temporary!(__tmp_41: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_41 = Rc::new(RefCell::new(
                    ({ std_chrono_duration_long__std_ratio_1__1000__::zero() })
                ))
            );
            operator_le_15(
                LvalueRef::bind((time).clone()),
                LvalueRef::bind(__tmp_41.as_pointer()),
            )
        })
    } {
        return;
    }
    let ns: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new(
        ({ duration_cast_8(LvalueRef::bind((time).clone())) }),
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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t0 : Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(( { std_chrono_steady_clock::now ( ) } ) )) ;
    let ms: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new({
        temporary!(__tmp_42: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_42 = Rc::new(RefCell::new(({ operator_literal_s_22(2_u64,) }))));
            temporary!(__tmp_43 = Rc::new(RefCell::new(({ operator_literal_ms_23(5_u64,) }))));
            operator_add_9(
                LvalueRef::bind(__tmp_42.as_pointer()),
                LvalueRef::bind(__tmp_43.as_pointer()),
            )
        })
    }));
    printf!(
        b"%ld\n",
        (({
            std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(ms.as_pointer()))
        }) as i64)
    );
    let s: Value<std_chrono_duration_long__std_ratio_1__1__> = Rc::new(RefCell::new(
        ({ duration_cast_5(LvalueRef::bind(ms.as_pointer())) }),
    ));
    printf!(
        b"%ld %d\n",
        (({ std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(s.as_pointer()),) })
            as i64),
        (({
            operator_gt_14(
                LvalueRef::bind(ms.as_pointer()),
                LvalueRef::bind(s.as_pointer()),
            )
        }) as i32)
    );
    object!(
        f,
        std_chrono_duration_double__std_ratio_1__1__::constructor_4_2(LvalueRef::bind(
            ms.as_pointer()
        ))
    );
    printf!(
        b"%g\n",
        ({ std_chrono_duration_double__std_ratio_1__1__::count(LvalueRef::bind(f.as_pointer()),) })
    );
    {
        temporary!(__tmp_44: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_44 = Rc::new(RefCell::new(({ operator_literal_ms_23(1_u64,) }))));
            sleep_for_24(LvalueRef::bind(__tmp_44.as_pointer()))
        })
    };
    let dt: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        temporary!(__tmp_45: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_45 = Rc::new(RefCell::new(({ std_chrono_steady_clock::now() }))));
            operator_sub_16(
                LvalueRef::bind(__tmp_45.as_pointer()),
                LvalueRef::bind(t0.as_pointer()),
            )
        })
    }));
    {
        temporary!(__tmp_46: Value<std_chrono_duration_long__std_ratio_1__1000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ((({
                std_chrono_duration_long__std_ratio_1__1000000__::count(LvalueRef::bind(
                    temporary!(
                        __tmp_46 = Rc::new(RefCell::new(
                            ({ duration_cast_6(LvalueRef::bind(dt.as_pointer()),) })
                        ))
                    ),
                ))
            }) >= 1000_i64) as i32)
        )
    };
    let now: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        temporary!(__tmp_47: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_47 = Rc::new(RefCell::new(( { std_chrono_system_clock::now ( ) } ) )))) , )
        })
    }));
    {
        temporary!(__tmp_48: Value<std_chrono_duration_long__std_ratio_3600__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ((({
                std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(temporary!(
                    __tmp_48 = Rc::new(RefCell::new(
                        ({ duration_cast_7(LvalueRef::bind(now.as_pointer()),) })
                    ))
                )))
            }) > 400000_i64) as i32)
        )
    };
    {
        temporary!(__tmp_49: Value<std_chrono_duration_long__std_ratio_3600__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%ld\n",
            (({
                temporary!(__tmp_49 = Rc::new(RefCell::new(({ operator_literal_h_20(1_u64,) }))));
                temporary!(__tmp_50 = Rc::new(RefCell::new(({ operator_literal_min_21(1_u64,) }))));
                operator_div_11(
                    LvalueRef::bind(__tmp_49.as_pointer()),
                    LvalueRef::bind(__tmp_50.as_pointer()),
                )
            }) as i64)
        )
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = is_steady_18.with(|_| ());
    let _ = is_steady_19.with(|_| ());
}
