extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static __is_ratio_v_0: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_1: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_2: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_3: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_4: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_5: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_6: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_7: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_8: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_9: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_10: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_11: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_12: Value<bool> = Rc::new(RefCell::new(true));
);
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn constructor_3_3(this: Ptr<Self>, count: LvalueRef<Const<u32>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_86400__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_86400__1__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = field!(other, count_).read();
            field!(this, count_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_86400__1__ {
        return {
            temporary!(__tmp_0: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_0 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::zero() }))
                    )),
                );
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
pub struct std_chrono_duration_values_long_ {}
impl std_chrono_duration_values_long_ {
    pub fn zero() -> i64 {
        return 0_i64;
    }
    pub fn max() -> i64 {
        return <i64>::MAX;
    }
    pub fn min() -> i64 {
        return -9223372036854775808 as i64;
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
thread_local!(
    pub static in_place_index_13: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_day {
    #[offset(0)]
    value_: u8,
}
impl std_chrono_day {
    pub fn constructor_2(this: Ptr<Self>, mut value: u32) {
        field!(this, value_).write(value as u8);
    }
    pub fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return field!(this, value_).read() as u32;
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((field!(this, value_).read() as i32) >= 1)
            && ((field!(this, value_).read() as i32) <= 31);
    }
    pub fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_1,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_1.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_3,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_3.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_pointer();
        let mut old: std_chrono_day = *this.upgrade().deref();
        {
            temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_5: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_5,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_5.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_5.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_pointer();
        let mut old: std_chrono_day = *this.upgrade().deref();
        {
            temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_7,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_7.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_7.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            std_chrono_day::__add(field!(this, value_).read() as u32, {
                std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind((n).clone()))
            })
        };
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            std_chrono_day::__add(
                field!(this, value_).read() as u32,
                -({
                    std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                        (n).clone(),
                    ))
                }),
            )
        };
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_day>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return { field!(this, value_).read() as i32 } == { field!(other, value_).read() as i32 };
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_day>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(field!(this, value_).read() as i32),
            &(field!(other, value_).read() as i32),
        ));
    }
    fn __add(mut value: u32, mut n: i64) -> u8 {
        return ((value as i64) + n) as u8;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut n: u32 = 17_u32;
    object!(d, std_chrono_day::constructor_2(n));
    assert!(({ std_chrono_day::to_u32(LvalueRef::bind(d.as_pointer()),) }) == 17_u32);
    return 0;
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = __is_ratio_v_0.with(|_| ());
    let _ = __is_ratio_v_1.with(|_| ());
    let _ = __is_ratio_v_2.with(|_| ());
    let _ = __is_ratio_v_3.with(|_| ());
    let _ = __is_ratio_v_4.with(|_| ());
    let _ = __is_ratio_v_5.with(|_| ());
    let _ = __is_ratio_v_6.with(|_| ());
    let _ = __is_ratio_v_7.with(|_| ());
    let _ = __is_ratio_v_8.with(|_| ());
    let _ = __is_ratio_v_9.with(|_| ());
    let _ = __is_ratio_v_10.with(|_| ());
    let _ = __is_ratio_v_11.with(|_| ());
    let _ = __is_ratio_v_12.with(|_| ());
    let _ = in_place_index_13.with(|_| ());
}
