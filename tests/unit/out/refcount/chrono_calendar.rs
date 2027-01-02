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
    pub static num_4: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_5: Value<i64> = Rc::new(RefCell::new((1000 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__1000_ {}
thread_local!(
    pub static num_7: Value<i64> = Rc::new(RefCell::new((1000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_8: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1000__1_ {}
thread_local!(
    pub static num_9: Value<i64> =
        Rc::new(RefCell::new((1000000000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_10: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1000000000__1_ {}
thread_local!(
    pub static num_11: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_12: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__1_ {}
thread_local!(
    pub static num_13: Value<i64> = Rc::new(RefCell::new((60_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_14: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_60__1_ {}
thread_local!(
    pub static num_15: Value<i64> = Rc::new(RefCell::new((3600_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_16: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_3600__1_ {}
thread_local!(
    pub static num_17: Value<i64> = Rc::new(RefCell::new((86400_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_18: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_86400__1_ {}
thread_local!(
    pub static num_19: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_20: Value<i64> = Rc::new(RefCell::new((86400 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__86400_ {}
thread_local!(
    pub static num_22: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_23: Value<i64> = Rc::new(RefCell::new((60 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__60_ {}
thread_local!(
    pub static num_25: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_26: Value<i64> = Rc::new(RefCell::new((3600000 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__3600000_ {}
thread_local!(
    pub static num_28: Value<i64> = Rc::new(RefCell::new((3600000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_29: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_3600000__1_ {}
thread_local!(
    pub static num_30: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_31: Value<i64> = Rc::new(RefCell::new((60000 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__60000_ {}
thread_local!(
    pub static num_33: Value<i64> = Rc::new(RefCell::new((60000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_34: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_60000__1_ {}
thread_local!(
    pub static num_35: Value<i64> =
        Rc::new(RefCell::new((3600000000000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_36: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_3600000000000__1_ {}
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
        field!(this, count_).write({ temporary!(__tmp_0: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(  { duration_cast_37 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_1: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(  { duration_cast_38 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
        return field!(this, count_).read();
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000000000__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = field!(other, count_).read();
            field!(this, count_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        return {
            temporary!(__tmp_2: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_2 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::zero() }))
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
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_3: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(  { duration_cast_39 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_4: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { duration_cast_40 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_5: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(  { duration_cast_41 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
        return field!(this, count_).read();
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_1__1000__ {
        return {
            temporary!(__tmp_6: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_6 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::zero() }))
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
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_7: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(  { duration_cast_42 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_8: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(  { duration_cast_43 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_9: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(  { duration_cast_44 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
        return field!(this, count_).read();
    }
    pub fn operator_inc_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1__> {
        let this = this.as_pointer();
        field!(this, count_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_10: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_10 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::zero() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn min() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_11: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_11 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::min() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn max() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_12: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_12 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::max() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_13: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(  { duration_cast_45 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_60__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
    pub fn operator_rem_assign_18_long(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_60__1__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = field!(other, count_).read();
            field!(this, count_).with_mut(|__v| *__v = *__v % __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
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
pub struct std_chrono_duration_long__std_ratio_3600__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
}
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
            temporary!(__tmp_14: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_14 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::zero() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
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
pub struct std_chrono_duration_long__std_ratio_31556952__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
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
pub struct std_chrono_duration_long__std_ratio_2629746__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
}
impl std_chrono_duration_long_double__std_ratio_1__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<f64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as f64);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std_chrono_duration_long_double__std_ratio_1__1__ {
    #[offset(0)]
    #[byte_size(16)]
    count_: f64,
}
impl std_chrono_duration_long_double__std_ratio_1__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
}
impl std_chrono_duration_double__std_ratio_1__1000__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<f64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as f64);
    }
}
impl std_chrono_duration_double__std_ratio_1__1000__ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long_double__std_ratio_1__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_15: Value<std_chrono_duration_double__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_double__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(  { duration_cast_46 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_double__std_ratio_1__1000__ {
    #[offset(0)]
    count_: f64,
}
impl std_chrono_duration_double__std_ratio_1__1000__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, count_).read();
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
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return field!(this , since_epoch_).read() ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, since_epoch_).write({ std_chrono_duration_long__std_ratio_1__1__::zero() });
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let d = d.const_cast();
        field!(this, since_epoch_).write(d.read());
    }
    pub fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1__ {
        let this = this.const_cast();
        return field!(this, since_epoch_).read();
    }
    pub fn min()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_16: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(  { std_chrono_duration_long__std_ratio_1__1__::min ( ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn max()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_17: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(  { std_chrono_duration_long__std_ratio_1__1__::max ( ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_86400__1__,
}
impl
    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, since_epoch_)
            .write({ std_chrono_duration_long__std_ratio_86400__1__::zero() });
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let d = d.const_cast();
        field!(this, since_epoch_).write(d.read());
    }
    pub fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_86400__1__ {
        let this = this.const_cast();
        return field!(this, since_epoch_).read();
    }    pub fn operator_add_assign ( this: LvalueRef<Self> , d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__ >>, ) -> LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >{
        let this = this.as_pointer();
        let d = d.const_cast();
        std_chrono_duration_long__std_ratio_86400__1__::operator_add_assign(
            LvalueRef::bind(field_ptr!(this, since_epoch_)),
            LvalueRef::bind((d).clone()),
        );
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_86400__1__,
}
impl std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ {
    pub fn constructor_2(
        this: Ptr<Self>,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let d = d.const_cast();
        field!(this, since_epoch_).write(d.read());
    }
    pub fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_86400__1__ {
        let this = this.const_cast();
        return field!(this, since_epoch_).read();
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
pub fn duration_cast_47(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_18: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_18 = Rc::new(RefCell::new(if (1000000000 as i64) == 1_i64 {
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
pub fn duration_cast_37(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_19: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_19 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_45(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_20: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_20 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_3600__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (60 as i64) as i64 })
                    } else {
                        if (60 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_3600__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (60 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_42(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_21: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_21 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                    (d).clone(),
                                ))
                            }) as i64
                        } * { (60 as i64) as i64 })
                    } else {
                        if (60 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_60__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_60__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (60 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_43(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_22: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_22 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (86400 as i64) as i64 })
                    } else {
                        if (86400 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_86400__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_86400__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (86400 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_48(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_23: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_23 = Rc::new(RefCell::new(if (86400 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    (d).clone(),
                                ))
                            }) as i64
                        } * { (1 as i64) as i64 })
                    } else {
                        if (1 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_1__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (86400 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1 as i64) as i64 })
                            } / { (86400 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_49(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_24: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_24 = Rc::new(RefCell::new(if (60 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    (d).clone(),
                                ))
                            }) as i64
                        } * { (1 as i64) as i64 })
                    } else {
                        if (1 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_1__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (60 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1 as i64) as i64 })
                            } / { (60 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_44(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_25: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_25 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_3600__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (3600 as i64) as i64 })
                    } else {
                        if (3600 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_3600__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (3600 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_39(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_26: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_26 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    (d).clone(),
                                ))
                            }) as i64
                        } * { (1000 as i64) as i64 })
                    } else {
                        if (1000 as i64) == 1_i64 {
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
                                } * { (1000 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_50(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_3600__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_27: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_3600__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_27 = Rc::new(RefCell::new(if (3600000 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (1 as i64) as i64 })
                    } else {
                        if (1 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_1__1000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (3600000 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1 as i64) as i64 })
                            } / { (3600000 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_40(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_28: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_28 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_3600__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (3600000 as i64) as i64 })
                    } else {
                        if (3600000 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_3600__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (3600000 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_51(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_29: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_29 = Rc::new(RefCell::new(if (60000 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (1 as i64) as i64 })
                    } else {
                        if (1 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_1__1000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (60000 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1 as i64) as i64 })
                            } / { (60000 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_41(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_30: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_30 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                    (d).clone(),
                                ))
                            }) as i64
                        } * { (60000 as i64) as i64 })
                    } else {
                        if (60000 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_60__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_60__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (60000 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_52(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_31: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_31 = Rc::new(RefCell::new(if (1000 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (1 as i64) as i64 })
                    } else {
                        if (1 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_1__1000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1000 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1 as i64) as i64 })
                            } / { (1000 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_53(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_32: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_32 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (1 as i64) as i64 })
                    } else {
                        if (1 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_1__1000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_38(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_33: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_33 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_3600__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (3600000000000 as i64) as i64 })
                    } else {
                        if (3600000000000 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_3600__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (3600000000000 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_46(
    d: LvalueRef<Const<std_chrono_duration_long_double__std_ratio_1__1__>>,
) -> std_chrono_duration_double__std_ratio_1__1000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_34: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_double__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_double__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_34 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long_double__std_ratio_1__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as f64
                        } * { (1000 as i64) as f64 })
                    } else {
                        if (1000 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long_double__std_ratio_1__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as f64
                            } / { (1 as i64) as f64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long_double__std_ratio_1__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as f64
                                } * { (1000 as i64) as f64 })
                            } / { (1 as i64) as f64 })
                        }
                    }))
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
impl std_chrono_duration_long_double__std_ratio_1__1__ {}
impl std_chrono_duration_double__std_ratio_1__1000__ {}
impl std_chrono_duration_double__std_ratio_1__1000__ {}
pub fn operator_add_54(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_36: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_35 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_36 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_37 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_add_55(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_39: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_38 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_39 = Rc::new(RefCell::new(a.read()))),
                                ))
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_40 = Rc::new(RefCell::new(b.read()))),
                                ))
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_56(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_42: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_41 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_42, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(__tmp_42.as_pointer(), LvalueRef::bind((a ).clone() )) )) , )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_43 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_add_57(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_45: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_44 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_45 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_46, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_3(__tmp_46.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_58(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_48: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_47 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_48 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_49 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_sub_59(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_51: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_50 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_51 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_52 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_sub_60(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_54: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_53 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_54 = Rc::new(RefCell::new(a.read()))),
                                ))
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_55 = Rc::new(RefCell::new(b.read()))),
                                ))
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_61(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_57: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_58: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_56 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_57 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_58, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_3(__tmp_58.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_62(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_60: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_59 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_60 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_61, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_4(__tmp_61.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_63(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_63: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_62 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_63 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_64, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(__tmp_64.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_64(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_66: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_65 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_66, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(__tmp_66.as_pointer(), LvalueRef::bind((a ).clone() )) )) , )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_67 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_eq_65(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_68: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            {
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_68 = Rc::new(RefCell::new(a.read()))
                )))
            }
        } == {
            {
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_69 = Rc::new(RefCell::new(b.read()))
                )))
            }
        })
    };
}
pub fn operator_eq_66(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_70: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            {
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_70 = Rc::new(RefCell::new(a.read()))
                )))
            }
        } == {
            {
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_71 = Rc::new(RefCell::new(b.read()))
                )))
            }
        })
    };
}
pub fn operator_cmp_67(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_72: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_72 = Rc::new(RefCell::new(a.read()))
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_73 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_68(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_74: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_75: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_74 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_75 = Rc::new(RefCell::new(b.read()))),
                ))
            }),
        ))
    };
}
pub fn operator_cmp_69(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_76: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_76,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                        __tmp_76.as_pointer(),
                        LvalueRef::bind((a).clone())
                    )
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_77 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_70(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_78: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_79: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_78 = Rc::new(RefCell::new(a.read()))
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_79 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_71(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_80: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_80,
                    std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                        __tmp_80.as_pointer(),
                        LvalueRef::bind((a).clone())
                    )
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_81 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_72(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_82: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_83: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(
                        __tmp_82,
                        std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(
                            __tmp_82.as_pointer(),
                            LvalueRef::bind((a).clone())
                        )
                    ),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_83 = Rc::new(RefCell::new(b.read()))),
                ))
            }),
        ))
    };
}
pub fn floor_73(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_86400__1__> = Rc::new(RefCell::new({
        duration_cast_48(LvalueRef::bind((d).clone()))
    }));
    if libcc2rs::is_gt({
        operator_cmp_69(
            LvalueRef::bind(t.as_pointer()),
            LvalueRef::bind((d).clone()),
        )
    }) {
        return {
            temporary!(__tmp_84: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_84 = Rc::new(RefCell::new(
                            ({
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(t.as_pointer()),
                                )
                            }) - 1_i64
                        ))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    return *t.borrow();
}
pub fn floor_74(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_1__1__> = Rc::new(RefCell::new({
        duration_cast_52(LvalueRef::bind((d).clone()))
    }));
    if libcc2rs::is_gt({
        operator_cmp_71(
            LvalueRef::bind(t.as_pointer()),
            LvalueRef::bind((d).clone()),
        )
    }) {
        return {
            temporary!(__tmp_85: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_85 = Rc::new(RefCell::new(
                            ({
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    t.as_pointer(),
                                ))
                            }) - 1_i64
                        ))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    return *t.borrow();
}
pub fn round_75(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    let below: Value<std_chrono_duration_long__std_ratio_1__1__> =
        Rc::new(RefCell::new({ floor_74(LvalueRef::bind((d).clone())) }));
    object!(above, std_chrono_duration_long__std_ratio_1__1__, |above| {
        temporary!(__tmp_86: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
            above.clone(),
            LvalueRef::bind(temporary!(
                __tmp_86 = Rc::new(RefCell::new(
                    ({
                        std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            below.as_pointer(),
                        ))
                    }) + 1_i64
                ))
            )),
        )
    });
    let to_below: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new({
        operator_sub_63(
            LvalueRef::bind((d).clone()),
            LvalueRef::bind(below.as_pointer()),
        )
    }));
    let to_above: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new({
        operator_sub_64(
            LvalueRef::bind(above.as_pointer()),
            LvalueRef::bind((d).clone()),
        )
    }));
    if {
        operator_eq_66(
            LvalueRef::bind(to_below.as_pointer()),
            LvalueRef::bind(to_above.as_pointer()),
        )
    } {
        return if (({
            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(below.as_pointer()))
        }) % 2_i64)
            == 0_i64
        {
            *below.borrow()
        } else {
            *above.borrow()
        };
    }
    return if libcc2rs::is_lt({
        operator_cmp_70(
            LvalueRef::bind(to_below.as_pointer()),
            LvalueRef::bind(to_above.as_pointer()),
        )
    }) {
        *below.borrow()
    } else {
        *above.borrow()
    };
}
pub fn abs_76(
    d: std_chrono_duration_long__std_ratio_1__1000__,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new(d));
    return {
        temporary!(__tmp_88: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_87: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            libcc2rs::is_gteq({
                temporary!(
                    __tmp_87 = Rc::new(RefCell::new({
                        std_chrono_duration_long__std_ratio_1__1000__::zero()
                    }))
                );
                operator_cmp_70(
                    LvalueRef::bind(d.as_pointer()),
                    LvalueRef::bind(__tmp_87.as_pointer()),
                )
            })
        } {
            *d.borrow()
        } else {
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_88 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(d.as_pointer()),
                                )
                            })
                        ))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    };
}
pub fn floor_77(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t = t.const_cast();
    return {
        temporary!(__tmp_90: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_89: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_89 = Rc::new(RefCell::new(  { temporary!(__tmp_90 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); floor_73 ( LvalueRef ::bind ( __tmp_90.as_pointer() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_78(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_92: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_91: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_91 = Rc::new(RefCell::new(  { temporary!(__tmp_92 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_add_54 ( LvalueRef ::bind ( __tmp_92.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_79(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ {
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_94: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_93: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_93 = Rc::new(RefCell::new(  { temporary!(__tmp_94 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_add_55 ( LvalueRef ::bind ( __tmp_94.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}pub fn operator_add_80 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__ >>, ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_96: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_95: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_95 = Rc::new(RefCell::new(  { temporary!(__tmp_96 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_add_57 ( LvalueRef ::bind ( __tmp_96.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}pub fn operator_add_81 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_98: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_97: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_97 = Rc::new(RefCell::new(  { temporary!(__tmp_98 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_add_58 ( LvalueRef ::bind ( __tmp_98.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_82(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_100: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_99: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_99 = Rc::new(RefCell::new(  { temporary!(__tmp_100 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_sub_59 ( LvalueRef ::bind ( __tmp_100.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_83(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ {
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_102: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_101: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_101 = Rc::new(RefCell::new(  { temporary!(__tmp_102 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_sub_60 ( LvalueRef ::bind ( __tmp_102.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_84(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_103: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_104: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_103 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_104 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_sub_59(
                LvalueRef::bind(__tmp_103.as_pointer()),
                LvalueRef::bind(__tmp_104.as_pointer()),
            )
        }
    };
}
pub fn operator_eq_85(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_105: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_106: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_105 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_106 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_eq_65(
                LvalueRef::bind(__tmp_105.as_pointer()),
                LvalueRef::bind(__tmp_106.as_pointer()),
            )
        }
    };
}
pub fn operator_cmp_86(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_107: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_108: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_107 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_108 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_cmp_67(
                LvalueRef::bind(__tmp_107.as_pointer()),
                LvalueRef::bind(__tmp_108.as_pointer()),
            )
        }
    };
}
pub fn operator_cmp_87(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_109: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_110: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_109 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_110 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_cmp_68(
                LvalueRef::bind(__tmp_109.as_pointer()),
                LvalueRef::bind(__tmp_110.as_pointer()),
            )
        }
    };
}
pub fn operator_cmp_88(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_111: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_112: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_111 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_112 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_cmp_72(
                LvalueRef::bind(__tmp_111.as_pointer()),
                LvalueRef::bind(__tmp_112.as_pointer()),
            )
        }
    };
}
pub fn __read_clock_89(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let time: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_113 = { time.as_pointer() };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw(id)) {
            Ok(__ts) => {
                (__tmp_113).with_mut(|__t| {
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
        temporary!(__tmp_114: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_114 = Rc::new(RefCell::new(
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
    pub static is_steady_90: Value<bool> = Rc::new(RefCell::new(false));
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
            temporary!(__tmp_115: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_115 = Rc::new(RefCell::new(  { __read_clock_89 ( libc::CLOCK_REALTIME , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t = t.const_cast();
        return {
            temporary!(__tmp_117: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_116: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_116 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_117 = Rc::new(RefCell::new({
                                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , )
                            }))
                        );
                        duration_cast_47(LvalueRef::bind(__tmp_117.as_pointer()))
                    }))
                )))
            }) as ::libc::time_t
        };
    }    pub fn from_time_t ( t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let t: Value<::libc::time_t> = Rc::new(RefCell::new(t));
        return {
            temporary!(__tmp_119: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_118: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_118, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_118.as_pointer(), LvalueRef::bind(temporary!(__tmp_119, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_119.as_pointer(), LvalueRef::bind((t .as_pointer() ).reinterpret_cast::<i64 >() )) ) )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
pub fn operator_literal_h_91(mut n: u64) -> std_chrono_duration_long__std_ratio_3600__1__ {
    return {
        temporary!(__tmp_120: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_3600__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_120 = Rc::new(RefCell::new(n as i64)))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_literal_min_92(mut n: u64) -> std_chrono_duration_long__std_ratio_60__1__ {
    return {
        temporary!(__tmp_121: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_121 = Rc::new(RefCell::new(n as i64)))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_literal_s_93(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1__ {
    return {
        temporary!(__tmp_122: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_122 = Rc::new(RefCell::new(n as i64)))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_literal_s_94(n: f64) -> std_chrono_duration_long_double__std_ratio_1__1__ {
    let n: Value<f64> = Rc::new(RefCell::new(n));
    return {
        let __v: Value<std_chrono_duration_long_double__std_ratio_1__1__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_duration_long_double__std_ratio_1__1__::constructor_3_1(
            __v.as_pointer(),
            LvalueRef::bind(n.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_literal_ms_95(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1000__ {
    return {
        temporary!(__tmp_123: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_123 = Rc::new(RefCell::new(n as i64)))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_literal_ns_96(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    return {
        temporary!(__tmp_124: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_124 = Rc::new(RefCell::new(n as i64)))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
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
#[is_three_way_comparable]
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
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_5_1(this: Ptr<Self>, mut first: Ptr<i8>, mut last: Ptr<i8>) {
        field!(this, data_).write(if { (first).clone() } == { (last).clone() } {
            Ptr::<i8>::null()
        } else {
            (first).clone()
        });
        field!(this, size_).write((((last).clone() - (first).clone()) as i64) as usize);
    }
}
thread_local!(
    pub static npos_97: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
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
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                field!(this, data_).cloned().offset((pos) as isize),
                if n < (field!(this, size_).read()).wrapping_sub(pos) {
                    n
                } else {
                    (field!(this, size_).read()).wrapping_sub(pos)
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_98(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_98(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
    pub fn find_45(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        'loop_: while pos < field!(this, size_).read() {
            'for_body: {
                if {
                    char_traits_eq_99(
                        LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize)),
                        LvalueRef::bind(c.as_pointer()),
                    )
                } {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_125: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_125 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_99(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_125.as_pointer()),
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
        {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: Ptr::<i8>::null(),
                size_: 0_usize,
            }
        }
    }
}
pub fn operator_eq_100(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_eq_101(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_cmp_102(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let mut order: i32 = {
        std_basic_string_view_char__std_char_traits_char__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    };
    return if order < 0 {
        *libcc2rs::strong_ordering_less().upgrade().deref()
    } else {
        if order > 0 {
            *libcc2rs::strong_ordering_greater().upgrade().deref()
        } else {
            *libcc2rs::strong_ordering_equivalent().upgrade().deref()
        }
    };
}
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
        {
            std_error_condition::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ generic_category_104() }).const_cast()),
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
                category_: (({ generic_category_104() }).const_cast()),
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
        {
            std_error_code::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ system_category_105() }).const_cast()),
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
                category_: (({ system_category_105() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_106(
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
            temporary!(__tmp_126: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_126 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_106(
                    LvalueRef::bind(__tmp_126.as_pointer()),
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
                    LvalueRef::bind(({ generic_category_104() }).const_cast()),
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
pub fn generic_category_104() -> LvalueRef<Const<std_error_category>> {
    let _ = category_107.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_107.with(|v| v.as_pointer()), __base));
}
pub fn system_category_105() -> LvalueRef<Const<std_error_category>> {
    let _ = category_108.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_108.with(|v| v.as_pointer()), __base));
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
            temporary!(__tmp_127: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_127, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_127.as_pointer(),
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
            temporary!(__tmp_129: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_128: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_128 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_129, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_129.as_pointer(),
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
            temporary!(__tmp_130: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_130 = Rc::new(RefCell::new({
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
            temporary!(__tmp_131: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_131 = Rc::new(RefCell::new({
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
    static category_107: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_107.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static category_108: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_108.with(Value::clone).as_pointer(),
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
pub struct std_chrono_local_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_last_spec {}
thread_local!(
    pub static last_109: Value<std_chrono_last_spec> =
        Rc::new(RefCell::new(<std_chrono_last_spec>::default()));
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
            temporary!(__tmp_133: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_132: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_132,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_132.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_133 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_132.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_135: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_134: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_134,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_134.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_135 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_134.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_pointer();
        let mut old: std_chrono_day = *this.upgrade().deref();
        {
            temporary!(__tmp_137: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_136: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_136,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_136.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_137 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_136.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_pointer();
        let mut old: std_chrono_day = *this.upgrade().deref();
        {
            temporary!(__tmp_139: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_138: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_138,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_138.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_139 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_138.as_pointer()),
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_month {
    #[offset(0)]
    value_: u8,
}
impl std_chrono_month {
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
            && ((field!(this, value_).read() as i32) <= 12);
    }
    pub fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_141: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_140: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_140,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_140.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_141 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_140.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_143: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_142: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_142,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_142.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_143 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_142.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_pointer();
        let mut old: std_chrono_month = *this.upgrade().deref();
        {
            temporary!(__tmp_145: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_144: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_144,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_144.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_145 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_144.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_pointer();
        let mut old: std_chrono_month = *this.upgrade().deref();
        {
            temporary!(__tmp_147: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_146: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_146,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_146.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_147 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_146.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_month> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            std_chrono_month::__add(field!(this, value_).read() as u32, {
                std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                    (n).clone(),
                ))
            })
        };
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_month> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            std_chrono_month::__add(
                field!(this, value_).read() as u32,
                -(({
                    std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                        (n).clone(),
                    ))
                }) % 12_i64),
            )
        };
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return { field!(this, value_).read() as i32 } == { field!(other, value_).read() as i32 };
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(field!(this, value_).read() as i32),
            &(field!(other, value_).read() as i32),
        ));
    }
    fn __add(mut value: u32, mut n: i64) -> u8 {
        let mut month: i64 = (((value as i64) + (n % 12_i64)) - 1_i64) % 12_i64;
        return ((if month < 0_i64 { month + 12_i64 } else { month }) + 1_i64) as u8;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(2)]
pub struct std_chrono_year {
    #[offset(0)]
    value_: i16,
}
impl std_chrono_year {
    pub fn constructor_2(this: Ptr<Self>, mut value: i32) {
        field!(this, value_).write(value as i16);
    }
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value_).read() as i32;
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(this, value_).read() as i32) != -32768_i32;
    }
    pub fn operator_pos(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.const_cast();
        return *this.upgrade().deref();
    }
    pub fn operator_neg(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.const_cast();
        return {
            let __v: Value<std_chrono_year> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year::constructor_2(__v.as_pointer(), -(field!(this, value_).read() as i32));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn is_leap(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (((field!(this, value_).read() as i32) % 4) == 0)
            && ((((field!(this, value_).read() as i32) % 100) != 0)
                || (((field!(this, value_).read() as i32) % 400) == 0));
    }
    pub fn min() -> std_chrono_year {
        return {
            let __v: Value<std_chrono_year> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year::constructor_2(__v.as_pointer(), -32767_i32);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn max() -> std_chrono_year {
        return {
            let __v: Value<std_chrono_year> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year::constructor_2(__v.as_pointer(), 32767);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_inc_10(this: LvalueRef<Self>) -> LvalueRef<std_chrono_year> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_149: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_148: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_148,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_148.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_149 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_148.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_11(this: LvalueRef<Self>) -> LvalueRef<std_chrono_year> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_151: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_150: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_150,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_150.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_151 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_150.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_pointer();
        let mut old: std_chrono_year = *this.upgrade().deref();
        {
            temporary!(__tmp_153: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_152: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_152,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_152.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_153 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_152.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_13(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_pointer();
        let mut old: std_chrono_year = *this.upgrade().deref();
        {
            temporary!(__tmp_155: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_154: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_154,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_154.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_155 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_154.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = ({ field!(this, value_).read() as i64 } + {
            {
                std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                    (n).clone(),
                ))
            }
        }) as i16;
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = ({ field!(this, value_).read() as i64 } - {
            {
                std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                    (n).clone(),
                ))
            }
        }) as i16;
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return { field!(this, value_).read() as i32 } == { field!(other, value_).read() as i32 };
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(field!(this, value_).read() as i32),
            &(field!(other, value_).read() as i32),
        ));
    }
}
pub fn operator_add_110(
    a: LvalueRef<Const<std_chrono_year>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        let __v: Value<std_chrono_year> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_year::constructor_2(
            __v.as_pointer(),
            ({ ({ std_chrono_year::to_i32(LvalueRef::bind((a).clone())) }) as i64 } + {
                {
                    std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                        (n).clone(),
                    ))
                }
            }) as i32,
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_weekday {
    #[offset(0)]
    value_: u8,
}
impl std_chrono_weekday {
    pub fn constructor_2(this: Ptr<Self>, mut value: u32) {
        field!(this, value_).write(if value == 7_u32 { 0_u32 } else { value } as u8);
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        field!(this, value_).write({ temporary!(__tmp_156: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_weekday::__of (   { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_156 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) }   )))) , ) }   , ) }   } );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        field!(this, value_).write({ temporary!(__tmp_157: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_weekday::__of (   { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_157 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) }   )))) , ) }   , ) }   } );
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(this, value_).read() as i32) <= 6;
    }
    pub fn c_encoding(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return field!(this, value_).read() as u32;
    }
    pub fn iso_encoding(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return if (field!(this, value_).read() as i32) == 0 {
            7
        } else {
            field!(this, value_).read() as i32
        } as u32;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_weekday>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return { field!(this, value_).read() as i32 } == { field!(other, value_).read() as i32 };
    }
    pub fn operator_inc_9(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_159: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_158: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_158,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_158.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_159 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_158.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_10(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_161: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_160: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_160,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_160.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_161 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_160.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_11(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_pointer();
        let mut old: std_chrono_weekday = *this.upgrade().deref();
        {
            temporary!(__tmp_163: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_162: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_162,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_162.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_163 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_162.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_pointer();
        let mut old: std_chrono_weekday = *this.upgrade().deref();
        {
            temporary!(__tmp_165: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_164: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_164,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_164.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_165 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_164.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            std_chrono_weekday::__of(
                { (field!(this, value_).read() as i64) - 4_i64 } + {
                    ({
                        std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                            (n).clone(),
                        ))
                    }) % 7_i64
                },
            )
        };
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_pointer();
        let n = n.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_167: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_166: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_166,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                        __tmp_166.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_167 = Rc::new(RefCell::new(
                                -(({
                                    std_chrono_duration_long__std_ratio_86400__1__::count(
                                        LvalueRef::bind((n).clone()),
                                    )
                                }) % 7_i64)
                            ))
                        ))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_166.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    fn __of(mut n: i64) -> u8 {
        let mut day: i64 = (n + 4_i64) % 7_i64;
        return if day < 0_i64 { day + 7_i64 } else { day } as u8;
    }
}
pub fn operator_sub_111(
    a: LvalueRef<Const<std_chrono_weekday>>,
    b: LvalueRef<Const<std_chrono_weekday>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_168: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_3(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_168 = Rc::new(RefCell::new(
                        ((({ std_chrono_weekday::c_encoding(LvalueRef::bind((a).clone()),) })
                            .wrapping_add(7_u32))
                        .wrapping_sub({
                            std_chrono_weekday::c_encoding(LvalueRef::bind((b).clone()))
                        }))
                        .wrapping_rem(7_u32)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(2)]
pub struct std_chrono_weekday_indexed {
    #[offset(0)]
    #[byte_size(1)]
    weekday_: std_chrono_weekday,
    #[offset(1)]
    index_: u8,
}
impl std_chrono_weekday_indexed {
    pub fn constructor_2(
        this: Ptr<Self>,
        day: LvalueRef<Const<std_chrono_weekday>>,
        mut index: u32,
    ) {
        let day = day.const_cast();
        field!(this, weekday_).write(day.read());
        field!(this, index_).write(index as u8);
    }
    pub fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.const_cast();
        return field!(this, weekday_).read();
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return field!(this, index_).read() as u32;
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_chrono_weekday::ok(LvalueRef::bind(field_ptr!(this, weekday_))) })
            && ((field!(this, index_).read() as i32) >= 1)
            && ((field!(this, index_).read() as i32) <= 5);
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_weekday_indexed>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({
            std_chrono_weekday::operator_eq(
                LvalueRef::bind(field_ptr!(this, weekday_)),
                LvalueRef::bind(field_ptr!(_a0, weekday_)),
            )
        }) && ({ field!(this, index_).read() as i32 } == {
            field!(_a0, index_).read() as i32
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_chrono_weekday_last {
    #[offset(0)]
    #[byte_size(1)]
    weekday_: std_chrono_weekday,
}
impl std_chrono_weekday_last {
    pub fn constructor_1(this: Ptr<Self>, day: LvalueRef<Const<std_chrono_weekday>>) {
        let day = day.const_cast();
        field!(this, weekday_).write(day.read());
    }
    pub fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.const_cast();
        return field!(this, weekday_).read();
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_chrono_weekday::ok(LvalueRef::bind(field_ptr!(this, weekday_))) };
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_weekday_last>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return {
            std_chrono_weekday::operator_eq(
                LvalueRef::bind(field_ptr!(this, weekday_)),
                LvalueRef::bind(field_ptr!(_a0, weekday_)),
            )
        };
    }
}
impl std_chrono_weekday {
    pub fn operator_index_15(
        this: LvalueRef<Const<Self>>,
        mut index: u32,
    ) -> std_chrono_weekday_indexed {
        let this = this.const_cast();
        return {
            let __v: Value<std_chrono_weekday_indexed> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_weekday_indexed::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind((this).clone()),
                index,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_chrono_weekday {
    pub fn operator_index_16(
        this: LvalueRef<Const<Self>>,
        mut _a0: std_chrono_last_spec,
    ) -> std_chrono_weekday_last {
        let this = this.const_cast();
        return {
            let __v: Value<std_chrono_weekday_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_weekday_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind((this).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_chrono_month_day_last {
    #[offset(0)]
    #[byte_size(1)]
    month_: std_chrono_month,
}
impl std_chrono_month_day_last {
    pub fn constructor_1(this: Ptr<Self>, m: LvalueRef<Const<std_chrono_month>>) {
        let m = m.const_cast();
        field!(this, month_).write(m.read());
    }
    pub fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.const_cast();
        return field!(this, month_).read();
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_chrono_month::ok(LvalueRef::bind(field_ptr!(this, month_))) };
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_month_day_last>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return {
            std_chrono_month::operator_eq(
                LvalueRef::bind(field_ptr!(this, month_)),
                LvalueRef::bind(field_ptr!(_a0, month_)),
            )
        };
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month_day_last>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_chrono_month::operator_cmp(
                LvalueRef::bind(field_ptr!(this, month_)),
                LvalueRef::bind(field_ptr!(other, month_)),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct std_chrono_year_month {
    #[offset(0)]
    #[byte_size(2)]
    year_: std_chrono_year,
    #[offset(2)]
    #[byte_size(1)]
    month_: std_chrono_month,
}
impl std_chrono_year_month {
    pub fn constructor_2(
        this: Ptr<Self>,
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
    ) {
        let y = y.const_cast();
        let m = m.const_cast();
        field!(this, year_).write(y.read());
        field!(this, month_).write(m.read());
    }
    pub fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.const_cast();
        return field!(this, year_).read();
    }
    pub fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.const_cast();
        return field!(this, month_).read();
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_chrono_year::ok(LvalueRef::bind(field_ptr!(this, year_))) })
            && ({ std_chrono_month::ok(LvalueRef::bind(field_ptr!(this, month_))) });
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({
            std_chrono_year::operator_eq(
                LvalueRef::bind(field_ptr!(this, year_)),
                LvalueRef::bind(field_ptr!(_a0, year_)),
            )
        }) && ({
            std_chrono_month::operator_eq(
                LvalueRef::bind(field_ptr!(this, month_)),
                LvalueRef::bind(field_ptr!(_a0, month_)),
            )
        });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year_month>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return if !({
            std_chrono_year::operator_eq(
                LvalueRef::bind(field_ptr!(this, year_)),
                LvalueRef::bind(field_ptr!(other, year_)),
            )
        }) {
            {
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, year_)),
                    LvalueRef::bind(field_ptr!(other, year_)),
                )
            }
        } else {
            {
                std_chrono_month::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, month_)),
                    LvalueRef::bind(field_ptr!(other, month_)),
                )
            }
        };
    }
}
pub fn operator_add_112(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    let mut m: i64 = {
        temporary!(__tmp_169: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            (({
                std_chrono_month::to_u32(LvalueRef::bind(temporary!(
                    __tmp_169 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                    }))
                )))
            }) as i64)
                - 1_i64
        } + {
            {
                std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                    (n).clone(),
                ))
            }
        })
    };
    let mut y: i64 = if m >= 0_i64 {
        m / 12_i64
    } else {
        -((11_i64 - m) / 12_i64)
    };
    return {
        temporary!(__tmp_171: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_170: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_172: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_170,
                    std_chrono_year::constructor_2(
                        __tmp_170.as_pointer(),
                        ({
                            ({
                                std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                                    __tmp_171 = Rc::new(RefCell::new({
                                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                                    }))
                                )))
                            }) as i64
                        } + { y }) as i32
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_172,
                    std_chrono_month::constructor_2(
                        __tmp_172.as_pointer(),
                        ((m - (y * 12_i64)) + 1_i64) as u32
                    )
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_113(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_174: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_173: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_175: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_173 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_174 = Rc::new(RefCell::new({
                                std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                            }))
                        );
                        operator_add_110(
                            LvalueRef::bind(__tmp_174.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_175 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_114(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_177: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_176: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_176,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_176.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_177 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_112(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_176.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_115(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_179: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_178: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_178,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_178.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_179 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_113(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_178.as_pointer()),
            )
        }
    };
}
impl std_chrono_year_month {
    pub fn operator_add_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_add_112(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month {
    pub fn operator_sub_assign_7(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_sub_114(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month {
    pub fn operator_add_assign_8(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_add_113(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month {
    pub fn operator_sub_assign_9(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_sub_115(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct std_chrono_year_month_day {
    #[offset(0)]
    #[byte_size(2)]
    year_: std_chrono_year,
    #[offset(2)]
    #[byte_size(1)]
    month_: std_chrono_month,
    #[offset(3)]
    #[byte_size(1)]
    day_: std_chrono_day,
}
impl std_chrono_year_month_day {
    pub fn constructor_2(
        this: Ptr<Self>,
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
        d: LvalueRef<Const<std_chrono_day>>,
    ) {
        let y = y.const_cast();
        let m = m.const_cast();
        let d = d.const_cast();
        field!(this, year_).write(y.read());
        field!(this, month_).write(m.read());
        field!(this, day_).write(d.read());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        this.write ( { temporary!(__tmp_180: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::__of (   { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_180 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) }   )))) , ) }   , ) }   } ) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        this.write ( { temporary!(__tmp_181: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::__of (   { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_181 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) }   )))) , ) }   , ) }   } ) ;
    }
    pub fn constructor_5(this: Ptr<Self>, date: LvalueRef<Const<std_chrono_year_month_day_last>>) {
        let date = date.const_cast();
        field!(this, year_)
            .write({ std_chrono_year_month_day_last::year(LvalueRef::bind((date).clone())) });
        field!(this, month_)
            .write({ std_chrono_year_month_day_last::month(LvalueRef::bind((date).clone())) });
        field!(this, day_)
            .write({ std_chrono_year_month_day_last::day(LvalueRef::bind((date).clone())) });
    }
    pub fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.const_cast();
        return field!(this, year_).read();
    }
    pub fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.const_cast();
        return field!(this, month_).read();
    }
    pub fn day(this: LvalueRef<Const<Self>>) -> std_chrono_day {
        let this = this.const_cast();
        return field!(this, day_).read();
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_chrono_year::ok(LvalueRef::bind(field_ptr!(this, year_))) })
            && ({ std_chrono_month::ok(LvalueRef::bind(field_ptr!(this, month_))) })
            && ({ std_chrono_day::ok(LvalueRef::bind(field_ptr!(this, day_))) })
            && (({ std_chrono_day::to_u32(LvalueRef::bind(field_ptr!(this, day_))) })
                <= ({
                    std_chrono_year_month_day::__last(
                        LvalueRef::bind(field_ptr!(this, year_)),
                        LvalueRef::bind(field_ptr!(this, month_)),
                    )
                }));
    }    pub fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.const_cast();
        let mut m: i64 =
            ({ std_chrono_month::to_u32(LvalueRef::bind(field_ptr!(this, month_))) }) as i64;
        let mut y: i64 = (({ std_chrono_year::to_i32(LvalueRef::bind(field_ptr!(this, year_))) })
            as i64)
            - ((if m <= 2_i64 { 1 } else { 0 }) as i64);
        let mut era: i64 = (if y >= 0_i64 { y } else { y - 399_i64 }) / 400_i64;
        let mut of_era: i64 = y - (era * 400_i64);
        let mut of_year: i64 =
            ((((153_i64 * (if m > 2_i64 { m - 3_i64 } else { m + 9_i64 })) + 2_i64) / 5_i64)
                + (({ std_chrono_day::to_u32(LvalueRef::bind(field_ptr!(this, day_))) }) as i64))
                - 1_i64;
        let mut n: i64 = (((of_era * 365_i64) + (of_era / 4_i64)) - (of_era / 100_i64)) + of_year;
        return {
            temporary!(__tmp_183: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_182: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_182, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(__tmp_182.as_pointer(), LvalueRef::bind(temporary!(__tmp_183 = Rc::new(RefCell::new(  ( ( era * 146097_i64 ) + n ) - 719468_i64   ))) )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____15(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.const_cast();
        return {
            temporary!(__tmp_185: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_184: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_184 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_185 = Rc::new(RefCell::new(  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind((this ).clone()) , ) }   )))) , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_day>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({
            std_chrono_year::operator_eq(
                LvalueRef::bind(field_ptr!(this, year_)),
                LvalueRef::bind(field_ptr!(_a0, year_)),
            )
        }) && (({
            std_chrono_month::operator_eq(
                LvalueRef::bind(field_ptr!(this, month_)),
                LvalueRef::bind(field_ptr!(_a0, month_)),
            )
        }) && ({
            std_chrono_day::operator_eq(
                LvalueRef::bind(field_ptr!(this, day_)),
                LvalueRef::bind(field_ptr!(_a0, day_)),
            )
        }));
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year_month_day>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        if !({
            std_chrono_year::operator_eq(
                LvalueRef::bind(field_ptr!(this, year_)),
                LvalueRef::bind(field_ptr!(other, year_)),
            )
        }) {
            return {
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, year_)),
                    LvalueRef::bind(field_ptr!(other, year_)),
                )
            };
        }
        if !({
            std_chrono_month::operator_eq(
                LvalueRef::bind(field_ptr!(this, month_)),
                LvalueRef::bind(field_ptr!(other, month_)),
            )
        }) {
            return {
                std_chrono_month::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, month_)),
                    LvalueRef::bind(field_ptr!(other, month_)),
                )
            };
        }
        return {
            std_chrono_day::operator_cmp(
                LvalueRef::bind(field_ptr!(this, day_)),
                LvalueRef::bind(field_ptr!(other, day_)),
            )
        };
    }
    pub fn __last(
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
    ) -> u32 {
        let y = y.const_cast();
        let m = m.const_cast();
        let mut n: u32 = { std_chrono_month::to_u32(LvalueRef::bind((m).clone())) };
        if n == 2_u32 {
            return if { std_chrono_year::is_leap(LvalueRef::bind((y).clone())) } {
                29
            } else {
                28
            } as u32;
        }
        return if (n == 4_u32) || (n == 6_u32) || (n == 9_u32) || (n == 11_u32) {
            30
        } else {
            31
        } as u32;
    }
    fn __of(mut n: i64) -> std_chrono_year_month_day {
        n += 719468_i64;
        let mut era: i64 = (if n >= 0_i64 { n } else { n - 146096_i64 }) / 146097_i64;
        let mut of_era: i64 = n - (era * 146097_i64);
        let mut y: i64 = (((of_era - (of_era / 1460_i64)) + (of_era / 36524_i64))
            - (of_era / 146096_i64))
            / 365_i64;
        let mut of_year: i64 = of_era - (((365_i64 * y) + (y / 4_i64)) - (y / 100_i64));
        let mut m: i64 = ((5_i64 * of_year) + 2_i64) / 153_i64;
        let mut d: i64 = (of_year - (((153_i64 * m) + 2_i64) / 5_i64)) + 1_i64;
        return {
            temporary!(__tmp_186: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_187: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_188: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_year_month_day> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_year_month_day::constructor_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_186,
                        std_chrono_year::constructor_2(
                            __tmp_186.as_pointer(),
                            ((y + (era * 400_i64)) + ((if m >= 10_i64 { 1 } else { 0 }) as i64))
                                as i32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_187,
                        std_chrono_month::constructor_2(
                            __tmp_187.as_pointer(),
                            if m < 10_i64 { m + 3_i64 } else { m - 9_i64 } as u32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_188,
                        std_chrono_day::constructor_2(__tmp_188.as_pointer(), d as u32)
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
pub fn operator_add_116(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_190: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_191: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_189: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_189,
                std_chrono_year_month::constructor_2(
                    __tmp_189.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_190 = Rc::new(RefCell::new({
                            std_chrono_year_month_day::year(LvalueRef::bind((a).clone()))
                        }))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_191 = Rc::new(RefCell::new({
                            std_chrono_year_month_day::month(LvalueRef::bind((a).clone()))
                        }))
                    ))
                )
            );
            operator_add_112(
                LvalueRef::bind(__tmp_189.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        }
    }));
    return {
        temporary!(__tmp_192: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_193: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_194: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_192 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_193 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_194 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::day(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_117(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_196: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_195: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_197: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_198: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_195 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_196 = Rc::new(RefCell::new({
                                std_chrono_year_month_day::year(LvalueRef::bind((a).clone()))
                            }))
                        );
                        operator_add_110(
                            LvalueRef::bind(__tmp_196.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_197 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_198 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::day(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_118(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_200: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_199: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_199,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_199.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_200 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_116(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_199.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_119(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_202: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_201: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_201,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_201.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_202 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_117(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_201.as_pointer()),
            )
        }
    };
}
impl std_chrono_year_month_day {
    pub fn operator_add_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_add_116(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month_day {
    pub fn operator_sub_assign_7(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_sub_118(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month_day {
    pub fn operator_add_assign_8(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_add_117(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month_day {
    pub fn operator_sub_assign_9(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_sub_119(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_chrono_year_month_day_last {
    #[offset(0)]
    #[byte_size(2)]
    year_: std_chrono_year,
    #[offset(2)]
    #[byte_size(1)]
    last_: std_chrono_month_day_last,
}
impl std_chrono_year_month_day_last {
    pub fn constructor_1(
        this: Ptr<Self>,
        y: LvalueRef<Const<std_chrono_year>>,
        last: LvalueRef<Const<std_chrono_month_day_last>>,
    ) {
        let y = y.const_cast();
        let last = last.const_cast();
        field!(this, year_).write(y.read());
        field!(this, last_).write(last.read());
    }
    pub fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.const_cast();
        return field!(this, year_).read();
    }
    pub fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.const_cast();
        return { std_chrono_month_day_last::month(LvalueRef::bind(field_ptr!(this, last_))) };
    }
    pub fn month_day_last(this: LvalueRef<Const<Self>>) -> std_chrono_month_day_last {
        let this = this.const_cast();
        return field!(this, last_).read();
    }
    pub fn day(this: LvalueRef<Const<Self>>) -> std_chrono_day {
        let this = this.const_cast();
        return {
            temporary!(__tmp_203: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_day> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_day::constructor_2(__v.as_pointer(), {
                    temporary!(
                        __tmp_203 = Rc::new(RefCell::new({
                            std_chrono_month_day_last::month(LvalueRef::bind(field_ptr!(
                                this, last_
                            )))
                        }))
                    );
                    std_chrono_year_month_day::__last(
                        LvalueRef::bind(field_ptr!(this, year_)),
                        LvalueRef::bind(__tmp_203.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }    pub fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.const_cast();
        return {
            temporary!(__tmp_205: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_206: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_204: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_204, std_chrono_year_month_day::constructor_2(__tmp_204.as_pointer(), LvalueRef::bind(field_ptr!(this , year_) ), LvalueRef::bind(temporary!(__tmp_205 = Rc::new(RefCell::new(  { std_chrono_month_day_last::month ( LvalueRef::bind(field_ptr!(this , last_) ) , ) }   ))) ), LvalueRef::bind(temporary!(__tmp_206 = Rc::new(RefCell::new(  { std_chrono_year_month_day_last::day ( LvalueRef::bind(this.clone()) , ) }   ))) )) )) , )
            }
        };
    }
    pub fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____11(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.const_cast();
        return {
            temporary!(__tmp_208: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_207: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_207 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_208 = Rc::new(RefCell::new(  { std_chrono_year_month_day_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind((this ).clone()) , ) }   )))) , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_chrono_year::ok(LvalueRef::bind(field_ptr!(this, year_))) })
            && ({ std_chrono_month_day_last::ok(LvalueRef::bind(field_ptr!(this, last_))) });
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_day_last>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({
            std_chrono_year::operator_eq(
                LvalueRef::bind(field_ptr!(this, year_)),
                LvalueRef::bind(field_ptr!(_a0, year_)),
            )
        }) && ({
            std_chrono_month_day_last::operator_eq(
                LvalueRef::bind(field_ptr!(this, last_)),
                LvalueRef::bind(field_ptr!(_a0, last_)),
            )
        });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year_month_day_last>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return if !({
            std_chrono_year::operator_eq(
                LvalueRef::bind(field_ptr!(this, year_)),
                LvalueRef::bind(field_ptr!(other, year_)),
            )
        }) {
            {
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, year_)),
                    LvalueRef::bind(field_ptr!(other, year_)),
                )
            }
        } else {
            {
                std_chrono_month_day_last::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, last_)),
                    LvalueRef::bind(field_ptr!(other, last_)),
                )
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(6)]
pub struct std_chrono_year_month_weekday {
    #[offset(0)]
    #[byte_size(2)]
    year_: std_chrono_year,
    #[offset(2)]
    #[byte_size(1)]
    month_: std_chrono_month,
    #[offset(3)]
    #[byte_size(2)]
    weekday_: std_chrono_weekday_indexed,
}
impl std_chrono_year_month_weekday {
    pub fn constructor_2(
        this: Ptr<Self>,
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
        day: LvalueRef<Const<std_chrono_weekday_indexed>>,
    ) {
        let y = y.const_cast();
        let m = m.const_cast();
        let day = day.const_cast();
        field!(this, year_).write(y.read());
        field!(this, month_).write(m.read());
        field!(this, weekday_).write(day.read());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        {
            temporary!(__tmp_209: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_210: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chrono_year_month_weekday::constructor_5(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_209,
                    std_chrono_year_month_day::constructor_3(
                        __tmp_209.as_pointer(),
                        LvalueRef::bind((date).clone())
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_210,
                    std_chrono_weekday::constructor_3(
                        __tmp_210.as_pointer(),
                        LvalueRef::bind((date).clone())
                    )
                )),
            )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        {
            temporary!(__tmp_211: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_212: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chrono_year_month_weekday::constructor_5(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_211,
                    std_chrono_year_month_day::constructor_4(
                        __tmp_211.as_pointer(),
                        LvalueRef::bind((date).clone())
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_212,
                    std_chrono_weekday::constructor_4(
                        __tmp_212.as_pointer(),
                        LvalueRef::bind((date).clone())
                    )
                )),
            )
        };
    }
    pub fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.const_cast();
        return field!(this, year_).read();
    }
    pub fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.const_cast();
        return field!(this, month_).read();
    }
    pub fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.const_cast();
        return {
            std_chrono_weekday_indexed::weekday(LvalueRef::bind(field_ptr!(this, weekday_)))
        };
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return { std_chrono_weekday_indexed::index(LvalueRef::bind(field_ptr!(this, weekday_))) };
    }
    pub fn weekday_indexed(this: LvalueRef<Const<Self>>) -> std_chrono_weekday_indexed {
        let this = this.const_cast();
        return field!(this, weekday_).read();
    }    pub fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.const_cast();
        let first : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_214: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_213: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_213, std_chrono_year_month_day::constructor_2(__tmp_213.as_pointer(), LvalueRef::bind(field_ptr!(this , year_) ), LvalueRef::bind(field_ptr!(this , month_) ), LvalueRef::bind(temporary!(__tmp_214, std_chrono_day::constructor_2(__tmp_214.as_pointer(), 1_u32 ) ) )) )) , ) }   } )) ;
        return {
            temporary!(__tmp_217: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_218: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_216: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_215: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_220: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_219: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_215 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_216 = Rc::new(RefCell::new({
                                temporary!(
                                    __tmp_217 = Rc::new(RefCell::new({
                                        std_chrono_year_month_weekday::weekday(LvalueRef::bind(
                                            this.clone(),
                                        ))
                                    }))
                                );
                                temporary!(
                                    __tmp_218,
                                    std_chrono_weekday::constructor_3(
                                        __tmp_218.as_pointer(),
                                        LvalueRef::bind(first.as_pointer())
                                    )
                                );
                                operator_sub_111(
                                    LvalueRef::bind(__tmp_217.as_pointer()),
                                    LvalueRef::bind(__tmp_218.as_pointer()),
                                )
                            }))
                        );
                        operator_add_78(
                            LvalueRef::bind(first.as_pointer()),
                            LvalueRef::bind(__tmp_216.as_pointer()),
                        )
                    }))
                );
                temporary!(
                    __tmp_219,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_219.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_220 = Rc::new(RefCell::new(
                                ((({
                                    std_chrono_year_month_weekday::index(LvalueRef::bind(
                                        this.clone(),
                                    ))
                                }) as i32)
                                    - 1)
                                    * 7
                            ))
                        ))
                    )
                );
                operator_add_78(
                    LvalueRef::bind(__tmp_215.as_pointer()),
                    LvalueRef::bind(__tmp_219.as_pointer()),
                )
            }
        };
    }
    pub fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____15(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.const_cast();
        return {
            temporary!(__tmp_222: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_221: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_221 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_222 = Rc::new(RefCell::new(  { std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind((this ).clone()) , ) }   )))) , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        if (!({ std_chrono_year::ok(LvalueRef::bind(field_ptr!(this, year_))) }))
            || (!({ std_chrono_month::ok(LvalueRef::bind(field_ptr!(this, month_))) }))
            || (!({ std_chrono_weekday_indexed::ok(LvalueRef::bind(field_ptr!(this, weekday_))) }))
        {
            return false;
        }
        return {
            temporary!(__tmp_225: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_224: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_223: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({ std_chrono_year_month_weekday::index(LvalueRef::bind(this.clone())) }) < 5_u32)
                || ({
                    std_chrono_month::operator_eq(
                        LvalueRef::bind(temporary!(
                            __tmp_223 = Rc::new(RefCell::new({
                                std_chrono_year_month_day::month(LvalueRef::bind(temporary!(
                                    __tmp_224,
                                    std_chrono_year_month_day::constructor_3(
                                        __tmp_224.as_pointer(),
                                        LvalueRef::bind(temporary!(
                                            __tmp_225 = Rc::new(RefCell::new({
                                                std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind((this ).clone()) , )
                                            }))
                                        ))
                                    )
                                )))
                            }))
                        )),
                        LvalueRef::bind(field_ptr!(this, month_)),
                    )
                })
        };
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_weekday>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({
            std_chrono_year::operator_eq(
                LvalueRef::bind(field_ptr!(this, year_)),
                LvalueRef::bind(field_ptr!(_a0, year_)),
            )
        }) && (({
            std_chrono_month::operator_eq(
                LvalueRef::bind(field_ptr!(this, month_)),
                LvalueRef::bind(field_ptr!(_a0, month_)),
            )
        }) && ({
            std_chrono_weekday_indexed::operator_eq(
                LvalueRef::bind(field_ptr!(this, weekday_)),
                LvalueRef::bind(field_ptr!(_a0, weekday_)),
            )
        }));
    }
    fn constructor_5(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_year_month_day>>,
        day: LvalueRef<Const<std_chrono_weekday>>,
    ) {
        let date = date.const_cast();
        let day = day.const_cast();
        field!(this, year_)
            .write({ std_chrono_year_month_day::year(LvalueRef::bind((date).clone())) });
        field!(this, month_)
            .write({ std_chrono_year_month_day::month(LvalueRef::bind((date).clone())) });
        {
            temporary!(__tmp_226: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chrono_weekday_indexed::constructor_2(
                field_ptr!(this, weekday_),
                LvalueRef::bind((day).clone()),
                ((({
                    std_chrono_day::to_u32(LvalueRef::bind(temporary!(
                        __tmp_226 = Rc::new(RefCell::new({
                            std_chrono_year_month_day::day(LvalueRef::bind((date).clone()))
                        }))
                    )))
                })
                .wrapping_sub(1_u32))
                .wrapping_div(7_u32))
                .wrapping_add(1_u32),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_chrono_year_month_weekday_last {
    #[offset(0)]
    #[byte_size(2)]
    year_: std_chrono_year,
    #[offset(2)]
    #[byte_size(1)]
    month_: std_chrono_month,
    #[offset(3)]
    #[byte_size(1)]
    weekday_: std_chrono_weekday_last,
}
impl std_chrono_year_month_weekday_last {
    pub fn constructor_1(
        this: Ptr<Self>,
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
        day: LvalueRef<Const<std_chrono_weekday_last>>,
    ) {
        let y = y.const_cast();
        let m = m.const_cast();
        let day = day.const_cast();
        field!(this, year_).write(y.read());
        field!(this, month_).write(m.read());
        field!(this, weekday_).write(day.read());
    }
    pub fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.const_cast();
        return field!(this, year_).read();
    }
    pub fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.const_cast();
        return field!(this, month_).read();
    }
    pub fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.const_cast();
        return { std_chrono_weekday_last::weekday(LvalueRef::bind(field_ptr!(this, weekday_))) };
    }
    pub fn weekday_last(this: LvalueRef<Const<Self>>) -> std_chrono_weekday_last {
        let this = this.const_cast();
        return field!(this, weekday_).read();
    }    pub fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.const_cast();
        let last : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_228: Value<std_chrono_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_227: Value<std_chrono_year_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(temporary!(__tmp_227, std_chrono_year_month_day_last::constructor_1(__tmp_227.as_pointer(), LvalueRef::bind(field_ptr!(this , year_) ), LvalueRef::bind(temporary!(__tmp_228, std_chrono_month_day_last::constructor_1(__tmp_228.as_pointer(), LvalueRef::bind(field_ptr!(this , month_) )) ) )) )) , ) }   } )) ;
        return {
            temporary!(__tmp_230: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_231: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_229: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_229 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_230,
                            std_chrono_weekday::constructor_3(
                                __tmp_230.as_pointer(),
                                LvalueRef::bind(last.as_pointer())
                            )
                        );
                        temporary!(
                            __tmp_231 = Rc::new(RefCell::new({
                                std_chrono_year_month_weekday_last::weekday(LvalueRef::bind(
                                    this.clone(),
                                ))
                            }))
                        );
                        operator_sub_111(
                            LvalueRef::bind(__tmp_230.as_pointer()),
                            LvalueRef::bind(__tmp_231.as_pointer()),
                        )
                    }))
                );
                operator_sub_82(
                    LvalueRef::bind(last.as_pointer()),
                    LvalueRef::bind(__tmp_229.as_pointer()),
                )
            }
        };
    }
    pub fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____11(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.const_cast();
        return {
            temporary!(__tmp_233: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_232: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_232 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_233 = Rc::new(RefCell::new(  { std_chrono_year_month_weekday_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind((this ).clone()) , ) }   )))) , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_chrono_year::ok(LvalueRef::bind(field_ptr!(this, year_))) })
            && ({ std_chrono_month::ok(LvalueRef::bind(field_ptr!(this, month_))) })
            && ({ std_chrono_weekday_last::ok(LvalueRef::bind(field_ptr!(this, weekday_))) });
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({
            std_chrono_year::operator_eq(
                LvalueRef::bind(field_ptr!(this, year_)),
                LvalueRef::bind(field_ptr!(_a0, year_)),
            )
        }) && (({
            std_chrono_month::operator_eq(
                LvalueRef::bind(field_ptr!(this, month_)),
                LvalueRef::bind(field_ptr!(_a0, month_)),
            )
        }) && ({
            std_chrono_weekday_last::operator_eq(
                LvalueRef::bind(field_ptr!(this, weekday_)),
                LvalueRef::bind(field_ptr!(_a0, weekday_)),
            )
        }));
    }
}
pub fn operator_add_120(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_235: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_236: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_234: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_234,
                std_chrono_year_month::constructor_2(
                    __tmp_234.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_235 = Rc::new(RefCell::new({
                            std_chrono_year_month_day_last::year(LvalueRef::bind((a).clone()))
                        }))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_236 = Rc::new(RefCell::new({
                            std_chrono_year_month_day_last::month(LvalueRef::bind((a).clone()))
                        }))
                    ))
                )
            );
            operator_add_112(
                LvalueRef::bind(__tmp_234.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        }
    }));
    return {
        temporary!(__tmp_237: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_239: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_238: Value<std_chrono_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_237 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_238,
                    std_chrono_month_day_last::constructor_1(
                        __tmp_238.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_239 = Rc::new(RefCell::new({
                                std_chrono_year_month::month(LvalueRef::bind(m.as_pointer()))
                            }))
                        ))
                    )
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_121(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_241: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_240: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_243: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_242: Value<std_chrono_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_240 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_241 = Rc::new(RefCell::new({
                                std_chrono_year_month_day_last::year(LvalueRef::bind((a).clone()))
                            }))
                        );
                        operator_add_110(
                            LvalueRef::bind(__tmp_241.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_242,
                    std_chrono_month_day_last::constructor_1(
                        __tmp_242.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_243 = Rc::new(RefCell::new({
                                std_chrono_year_month_day_last::month(LvalueRef::bind((a).clone()))
                            }))
                        ))
                    )
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_122(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_245: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_244: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_244,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_244.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_245 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_120(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_244.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_123(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_247: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_246: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_246,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_246.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_247 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_121(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_246.as_pointer()),
            )
        }
    };
}
impl std_chrono_year_month_day_last {
    pub fn operator_add_assign_2(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_add_120(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month_day_last {
    pub fn operator_sub_assign_3(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_sub_122(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month_day_last {
    pub fn operator_add_assign_4(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_add_121(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month_day_last {
    pub fn operator_sub_assign_5(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_sub_123(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_add_124(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_249: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_250: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_248: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_248,
                std_chrono_year_month::constructor_2(
                    __tmp_248.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_249 = Rc::new(RefCell::new({
                            std_chrono_year_month_weekday::year(LvalueRef::bind((a).clone()))
                        }))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_250 = Rc::new(RefCell::new({
                            std_chrono_year_month_weekday::month(LvalueRef::bind((a).clone()))
                        }))
                    ))
                )
            );
            operator_add_112(
                LvalueRef::bind(__tmp_248.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        }
    }));
    return {
        temporary!(__tmp_251: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_252: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_253: Value<std_chrono_weekday_indexed > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_251 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_252 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_253 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday::weekday_indexed(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_125(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_255: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_254: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_256: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_257: Value<std_chrono_weekday_indexed > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_254 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_255 = Rc::new(RefCell::new({
                                std_chrono_year_month_weekday::year(LvalueRef::bind((a).clone()))
                            }))
                        );
                        operator_add_110(
                            LvalueRef::bind(__tmp_255.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_256 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_257 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday::weekday_indexed(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_126(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_259: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_258: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_258,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_258.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_259 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_124(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_258.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_127(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_261: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_260: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_260,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_260.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_261 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_125(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_260.as_pointer()),
            )
        }
    };
}
impl std_chrono_year_month_weekday {
    pub fn operator_add_assign_5(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_add_124(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month_weekday {
    pub fn operator_sub_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_sub_126(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month_weekday {
    pub fn operator_add_assign_7(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_add_125(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month_weekday {
    pub fn operator_sub_assign_8(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_sub_127(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_add_128(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_263: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_264: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_262: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_262,
                std_chrono_year_month::constructor_2(
                    __tmp_262.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_263 = Rc::new(RefCell::new({
                            std_chrono_year_month_weekday_last::year(LvalueRef::bind((a).clone()))
                        }))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_264 = Rc::new(RefCell::new({
                            std_chrono_year_month_weekday_last::month(LvalueRef::bind((a).clone()))
                        }))
                    ))
                )
            );
            operator_add_112(
                LvalueRef::bind(__tmp_262.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        }
    }));
    return {
        temporary!(__tmp_265: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_266: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_267: Value<std_chrono_weekday_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_265 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_266 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_267 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday_last::weekday_last(LvalueRef::bind(
                            (a).clone(),
                        ))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_129(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_269: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_268: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_270: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_271: Value<std_chrono_weekday_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_268 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_269 = Rc::new(RefCell::new({
                                std_chrono_year_month_weekday_last::year(LvalueRef::bind(
                                    (a).clone(),
                                ))
                            }))
                        );
                        operator_add_110(
                            LvalueRef::bind(__tmp_269.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_270 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday_last::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_271 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday_last::weekday_last(LvalueRef::bind(
                            (a).clone(),
                        ))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_130(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_273: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_272: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_272,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_272.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_273 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_128(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_272.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_131(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_275: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_274: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_274,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_274.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_275 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_129(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_274.as_pointer()),
            )
        }
    };
}
impl std_chrono_year_month_weekday_last {
    pub fn operator_add_assign_2(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday_last> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_add_128(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month_weekday_last {
    pub fn operator_sub_assign_3(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday_last> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_sub_130(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month_weekday_last {
    pub fn operator_add_assign_4(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday_last> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_add_129(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_year_month_weekday_last {
    pub fn operator_sub_assign_5(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday_last> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = {
            operator_sub_131(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_div_132(
    a: LvalueRef<Const<std_chrono_year>>,
    b: LvalueRef<Const<std_chrono_month>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        let __v: Value<std_chrono_year_month> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_year_month::constructor_2(
            __v.as_pointer(),
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_div_133(a: LvalueRef<Const<std_chrono_year>>, mut b: i32) -> std_chrono_year_month {
    let a = a.const_cast();
    return {
        temporary!(__tmp_276: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(temporary!(
                    __tmp_276,
                    std_chrono_month::constructor_2(__tmp_276.as_pointer(), b as u32)
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_div_134(
    a: LvalueRef<Const<std_chrono_year_month>>,
    mut b: i32,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    return {
        temporary!(__tmp_277: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_278: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_279: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_277 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_278 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_279,
                    std_chrono_day::constructor_2(__tmp_279.as_pointer(), b as u32)
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_div_135(
    a: LvalueRef<Const<std_chrono_year_month>>,
    mut _a1: std_chrono_last_spec,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    return {
        temporary!(__tmp_280: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_282: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_281: Value<std_chrono_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_280 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_281,
                    std_chrono_month_day_last::constructor_1(
                        __tmp_281.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_282 = Rc::new(RefCell::new({
                                std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                            }))
                        ))
                    )
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_div_136(
    a: LvalueRef<Const<std_chrono_year_month>>,
    b: LvalueRef<Const<std_chrono_weekday_indexed>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_283: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_284: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_283 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_284 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind((b).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_div_137(
    a: LvalueRef<Const<std_chrono_year_month>>,
    b: LvalueRef<Const<std_chrono_weekday_last>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_285: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_286: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_285 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_286 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind((b).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn __fractional_width_138(mut den: i64) -> u32 {
    let mut twos: u32 = 0_u32;
    let mut fives: u32 = 0_u32;
    'loop_: while (den % 2_i64) == 0_i64 {
        'for_body: {
            twos.prefix_inc();
        }
        den /= 2_i64;
    }
    'loop_: while (den % 5_i64) == 0_i64 {
        'for_body: {
            fives.prefix_inc();
        }
        den /= 5_i64;
    }
    let mut width: u32 = if twos > fives { twos } else { fives };
    return if den != 1_i64 {
        6_u32
    } else {
        if width > 18_u32 { 18_u32 } else { width }
    };
}
pub fn __pow10_139(mut n: u32) -> i64 {
    let mut value: i64 = 1_i64;
    'loop_: while n != 0_u32 {
        'for_body: {
            value *= 10_i64;
        }
        n.prefix_dec();
    }
    return value;
}
thread_local!(
    pub static fractional_width_140: Value<u32> =
        Rc::new(RefCell::new({ __fractional_width_138(1000 as i64) }));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___ {
    #[offset(0)]
    negative_: bool,
    #[offset(8)]
    #[byte_size(8)]
    hours_: std_chrono_duration_long__std_ratio_3600__1__,
    #[offset(16)]
    #[byte_size(8)]
    minutes_: std_chrono_duration_long__std_ratio_60__1__,
    #[offset(24)]
    #[byte_size(8)]
    seconds_: std_chrono_duration_long__std_ratio_1__1__,
    #[offset(32)]
    #[byte_size(8)]
    subseconds_: std_chrono_duration_long__std_ratio_1__1000__,
}
impl std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___ {
    pub fn constructor_2(this: Ptr<Self>, d: std_chrono_duration_long__std_ratio_1__1000__) {
        let d: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new(d));
        field!(this, negative_).write({ temporary!(__tmp_287: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));libcc2rs::is_lt(   { temporary!(__tmp_287 = Rc::new(RefCell::new(  { std_chrono_duration_long__std_ratio_1__1000__::zero ( ) }   ))); operator_cmp_70 ( LvalueRef ::bind ( d .as_pointer() ) , LvalueRef ::bind ( __tmp_287.as_pointer() ) , ) }    ) } );
        field!(this, hours_).write({ temporary!(__tmp_288: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_288 = Rc::new(RefCell::new(  { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( {  *d.borrow()   } , ) }   ))); duration_cast_50 ( LvalueRef ::bind ( __tmp_288.as_pointer() ) , ) }   } );
        field!(this, minutes_).write({ temporary!(__tmp_290: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_289: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_289 = Rc::new(RefCell::new(  { temporary!(__tmp_290 = Rc::new(RefCell::new(  { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( {  *d.borrow()   } , ) }   ))); operator_sub_61 ( LvalueRef ::bind ( __tmp_290.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , hours_) ) , ) }   ))); duration_cast_51 ( LvalueRef ::bind ( __tmp_289.as_pointer() ) , ) }   } );
        field!(this, seconds_).write({ temporary!(__tmp_293: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_292: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_291: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_291 = Rc::new(RefCell::new(  { temporary!(__tmp_292 = Rc::new(RefCell::new(  { temporary!(__tmp_293 = Rc::new(RefCell::new(  { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( {  *d.borrow()   } , ) }   ))); operator_sub_61 ( LvalueRef ::bind ( __tmp_293.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , hours_) ) , ) }   ))); operator_sub_62 ( LvalueRef ::bind ( __tmp_292.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , minutes_) ) , ) }   ))); duration_cast_52 ( LvalueRef ::bind ( __tmp_291.as_pointer() ) , ) }   } );
        field!(this, subseconds_).write({ temporary!(__tmp_297: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_296: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_295: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_294: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_294 = Rc::new(RefCell::new(  { temporary!(__tmp_295 = Rc::new(RefCell::new(  { temporary!(__tmp_296 = Rc::new(RefCell::new(  { temporary!(__tmp_297 = Rc::new(RefCell::new(  { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( {  *d.borrow()   } , ) }   ))); operator_sub_61 ( LvalueRef ::bind ( __tmp_297.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , hours_) ) , ) }   ))); operator_sub_62 ( LvalueRef ::bind ( __tmp_296.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , minutes_) ) , ) }   ))); operator_sub_63 ( LvalueRef ::bind ( __tmp_295.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , seconds_) ) , ) }   ))); duration_cast_53 ( LvalueRef ::bind ( __tmp_294.as_pointer() ) , ) }   } );
    }
    pub fn hours(this: LvalueRef<Const<Self>>) -> std_chrono_duration_long__std_ratio_3600__1__ {
        let this = this.const_cast();
        return field!(this, hours_).read();
    }
    pub fn minutes(this: LvalueRef<Const<Self>>) -> std_chrono_duration_long__std_ratio_60__1__ {
        let this = this.const_cast();
        return field!(this, minutes_).read();
    }
    pub fn seconds(this: LvalueRef<Const<Self>>) -> std_chrono_duration_long__std_ratio_1__1__ {
        let this = this.const_cast();
        return field!(this, seconds_).read();
    }
    pub fn subseconds(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1000__ {
        let this = this.const_cast();
        return field!(this, subseconds_).read();
    }
    fn __abs(
        mut d: std_chrono_duration_long__std_ratio_1__1000__,
    ) -> std_chrono_duration_long__std_ratio_1__1000__ {
        {
            return { abs_76(d) };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static January_141: Value<std_chrono_month> = Rc::new(RefCell::new({
        let __v: Value<std_chrono_month> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_month::constructor_2(__v.as_pointer(), 1_u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static February_142: Value<std_chrono_month> = Rc::new(RefCell::new({
        let __v: Value<std_chrono_month> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_month::constructor_2(__v.as_pointer(), 2_u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static Thursday_143: Value<std_chrono_weekday> = Rc::new(RefCell::new({
        let __v: Value<std_chrono_weekday> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_weekday::constructor_2(__v.as_pointer(), 4_u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn operator_literal_y_144(mut n: u64) -> std_chrono_year {
    return {
        let __v: Value<std_chrono_year> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_year::constructor_2(__v.as_pointer(), n as i32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_eq_145(
    a: LvalueRef<Const<std_chrono_leap_second>>,
    b: LvalueRef<Const<std_chrono_leap_second>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_eq_85(
            LvalueRef::bind(field_ptr!(a, date_)),
            LvalueRef::bind(field_ptr!(b, date_)),
        )
    };
}
pub fn operator_cmp_146(
    a: LvalueRef<Const<std_chrono_leap_second>>,
    b: LvalueRef<Const<std_chrono_leap_second>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_cmp_86(
            LvalueRef::bind(field_ptr!(a, date_)),
            LvalueRef::bind(field_ptr!(b, date_)),
        )
    };
}
pub fn operator_cmp_147(
    a: LvalueRef<Const<std_chrono_leap_second>>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_cmp_88(
            LvalueRef::bind(field_ptr!(a, date_)),
            LvalueRef::bind((b).clone()),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_chrono_leap_second {
    #[offset(0)]
    #[byte_size(8)]
    date_:
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    #[offset(8)]
    #[byte_size(8)]
    value_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_leap_second {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut date: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
        mut value: std_chrono_duration_long__std_ratio_1__1__,
    ) {
        field!(this, date_).write(date);
        field!(this, value_).write(value);
    }
    pub fn date(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        let this = this.const_cast();
        return field!(this, date_).read();
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> std_chrono_duration_long__std_ratio_1__1__ {
        let this = this.const_cast();
        return field!(this, value_).read();
    }
}
pub fn __cpp2rust_check_thread_148(mut error: i32) {
    if error != 0 {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_system_error as ZeroInitialization>::zero_init());
                std_system_error::constructor_4(
                    __p.clone(),
                    error,
                    LvalueRef::bind(({ generic_category_104() }).const_cast()),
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
        {
            __cpp2rust_check_thread_148(libcc2rs::c_pthread_mutex_lock(field_ptr!(this, mutex_)))
        };
    }
    pub fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return libcc2rs::c_pthread_mutex_trylock(field_ptr!(this, mutex_)) == 0;
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_unlock(field_ptr!(this, mutex_));
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadMutex> {
        let this = this.as_pointer();
        return field_ptr!(this, mutex_);
    }
}
impl Destructible for std_mutex {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_destroy(field_ptr!(this, mutex_));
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
        {
            std_mutex::lock(LvalueRef::bind((field!(this, mutex_).cloned()).clone()))
        };
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_mutex::unlock(LvalueRef::bind((field!(this, mutex_).cloned()).clone()))
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct std_chrono_sys_info {
    #[offset(0)]
    #[byte_size(8)]
    pub begin:
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    #[offset(8)]
    #[byte_size(8)]
    pub end:
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    #[offset(16)]
    #[byte_size(8)]
    pub offset: std_chrono_duration_long__std_ratio_1__1__,
    #[offset(24)]
    #[byte_size(8)]
    pub save: std_chrono_duration_long__std_ratio_60__1__,
    #[offset(32)]
    #[byte_size(32)]
    pub abbrev: Vec<i8>,
}
impl std_chrono_sys_info {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_chrono_sys_info>) {
        let _a0 = _a0.as_pointer();
        field!(this, begin).write({ (*_a0.upgrade().deref()).begin });
        field!(this, end).write({ (*_a0.upgrade().deref()).end });
        field!(this, offset).write({ (*_a0.upgrade().deref()).offset });
        field!(this, save).write({ (*_a0.upgrade().deref()).save });
        field!(this, abbrev)
            .write(field!(_a0, abbrev).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_1(field_ptr!(this, begin)) ;
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_1(field_ptr!(this, end)) ;
        field!(this, offset).write(<std_chrono_duration_long__std_ratio_1__1__>::default());
        field!(this, save).write(<std_chrono_duration_long__std_ratio_60__1__>::default());
        field!(this, abbrev).write(vec![0]);
    }
}
thread_local!(
    pub static unique_149: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static nonexistent_150: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static ambiguous_151: Value<i32> = Rc::new(RefCell::new(2));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(136)]
pub struct std_chrono_local_info {
    #[offset(0)]
    pub result: i32,
    #[offset(8)]
    #[byte_size(64)]
    pub first: std_chrono_sys_info,
    #[offset(72)]
    #[byte_size(64)]
    pub second: std_chrono_sys_info,
}
impl std_chrono_local_info {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, result).write(0_i32);
        std_chrono_sys_info::constructor_1(field_ptr!(this, first));
        std_chrono_sys_info::constructor_1(field_ptr!(this, second));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_chrono_local_info>) {
        let _a0 = _a0.as_pointer();
        field!(this, result).write({ (*_a0.upgrade().deref()).result });
        std_chrono_sys_info::constructor_3(
            field_ptr!(this, first),
            RvalueRef::bind(field_ptr!(_a0, first)),
        );
        std_chrono_sys_info::constructor_3(
            field_ptr!(this, second),
            RvalueRef::bind(field_ptr!(_a0, second)),
        );
    }
}
pub type std_chrono_choose = i32;
pub const std_chrono_choose_earliest: std_chrono_choose = 0;
pub const std_chrono_choose_latest: std_chrono_choose = 1;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_chrono_nonexistent_local_time {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
}
impl std_chrono_nonexistent_local_time {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_chrono_nonexistent_local_time>(
            c"NSt6chrono22nonexistent_local_timeE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_chrono_nonexistent_local_time>(offset_of_field!(
                    std_chrono_nonexistent_local_time,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_chrono_nonexistent_local_time>() {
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
                .derived_ptr::<std_chrono_nonexistent_local_time>(offset_of_field!(
                    std_chrono_nonexistent_local_time,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_chrono_nonexistent_local_time>(offset_of_field!(
                    std_chrono_nonexistent_local_time,
                    __base
                ));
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
impl std_chrono_nonexistent_local_time {
    fn delete_virtual(__p: Ptr<std_chrono_nonexistent_local_time>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_chrono_nonexistent_local_time {
    fn destroy_virtual(this: LvalueRef<std_chrono_nonexistent_local_time>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_chrono_nonexistent_local_time {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_chrono_nonexistent_local_time>>,
    ) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_chrono_nonexistent_local_time::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_chrono_nonexistent_local_time>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_chrono_nonexistent_local_time::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_chrono_ambiguous_local_time {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
}
impl std_chrono_ambiguous_local_time {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_chrono_ambiguous_local_time>(
            c"NSt6chrono20ambiguous_local_timeE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_chrono_ambiguous_local_time>(offset_of_field!(
                    std_chrono_ambiguous_local_time,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_chrono_ambiguous_local_time>() {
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
                .derived_ptr::<std_chrono_ambiguous_local_time>(offset_of_field!(
                    std_chrono_ambiguous_local_time,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_chrono_ambiguous_local_time>(offset_of_field!(
                    std_chrono_ambiguous_local_time,
                    __base
                ));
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
impl std_chrono_ambiguous_local_time {
    fn delete_virtual(__p: Ptr<std_chrono_ambiguous_local_time>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_chrono_ambiguous_local_time {
    fn destroy_virtual(this: LvalueRef<std_chrono_ambiguous_local_time>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_chrono_ambiguous_local_time {
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_chrono_ambiguous_local_time>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_chrono_ambiguous_local_time::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_chrono_ambiguous_local_time>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_chrono_ambiguous_local_time::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_chrono___zone_rule_change {
    #[offset(0)]
    pub kind: i8,
    #[offset(4)]
    pub month: i32,
    #[offset(8)]
    pub week: i32,
    #[offset(12)]
    pub day: i32,
    #[offset(16)]
    pub time: i64,
}
impl std_chrono___zone_rule_change {
    pub fn seconds_in(this: LvalueRef<Const<Self>>, mut year: i32) -> i64 {
        let this = this.const_cast();
        let first : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_300: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_299: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_298: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_298 = Rc::new(RefCell::new(  { temporary!(__tmp_299 = Rc::new(RefCell::new(  { temporary!(__tmp_300, std_chrono_year::constructor_2(__tmp_300.as_pointer(), year ) ); operator_div_132 ( LvalueRef ::bind ( __tmp_300.as_pointer() ) , LvalueRef ::bind ( January_141.with(|v| v.as_pointer()) ) , ) }   ))); operator_div_134 ( LvalueRef ::bind ( __tmp_299.as_pointer() ) , 1 , ) }   )))) , ) }   } )) ;
        if (field!(this, kind).read() as i32) == (('J' as i8) as i32) {
            let mut passed: bool = {
                temporary!(__tmp_301: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_chrono_year::is_leap(LvalueRef::bind(temporary!(
                        __tmp_301,
                        std_chrono_year::constructor_2(__tmp_301.as_pointer(), year)
                    )))
                }) && (field!(this, day).read() >= 60)
            };
            return (((field!(this, day).read() - (if passed { 0 } else { 1 })) as i64)
                * 86400_i64)
                + field!(this, time).read();
        }
        if (field!(this, kind).read() as i32) == (('n' as i8) as i32) {
            return ((field!(this, day).read() as i64) * 86400_i64) + field!(this, time).read();
        }
        let date: Value<std_chrono_year_month> = Rc::new(RefCell::new({
            temporary!(__tmp_302: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_303: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_302,
                    std_chrono_year::constructor_2(__tmp_302.as_pointer(), year)
                );
                temporary!(
                    __tmp_303,
                    std_chrono_month::constructor_2(
                        __tmp_303.as_pointer(),
                        field!(this, month).read() as u32
                    )
                );
                operator_div_132(
                    LvalueRef::bind(__tmp_302.as_pointer()),
                    LvalueRef::bind(__tmp_303.as_pointer()),
                )
            }
        }));
        object!(
            on,
            std_chrono_weekday::constructor_2(field!(this, day).read() as u32)
        );
        let found : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_305: Value<std_chrono_weekday_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_304: Value<std_chrono_year_month_weekday_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_307: Value<std_chrono_weekday_indexed > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_306: Value<std_chrono_year_month_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));if   field!(this , week).read() == 5   {   { std_chrono_year_month_weekday_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(temporary!(__tmp_304 = Rc::new(RefCell::new(  { temporary!(__tmp_305 = Rc::new(RefCell::new(  { std_chrono_weekday :: operator_index_16 ( LvalueRef::bind(on .as_pointer() ) , last_109 .with(|rc| *rc.borrow()) , ) }   ))); operator_div_137 ( LvalueRef ::bind ( date .as_pointer() ) , LvalueRef ::bind ( __tmp_305.as_pointer() ) , ) }   )))) , ) }   } else {   { std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_306 = Rc::new(RefCell::new(  { temporary!(__tmp_307 = Rc::new(RefCell::new(  { std_chrono_weekday :: operator_index_15 ( LvalueRef::bind(on .as_pointer() ) ,   field!(this , week).read() as u32   , ) }   ))); operator_div_136 ( LvalueRef ::bind ( date .as_pointer() ) , LvalueRef ::bind ( __tmp_307.as_pointer() ) , ) }   )))) , ) }   } } )) ;
        return {
            temporary!(__tmp_308: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({
                std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(temporary!(
                    __tmp_308 = Rc::new(RefCell::new({
                        operator_sub_84(
                            LvalueRef::bind(found.as_pointer()),
                            LvalueRef::bind(first.as_pointer()),
                        )
                    }))
                )))
            }) * 86400_i64)
                + field!(this, time).read()
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_chrono___zone_rule_change {
    fn default() -> Self {
        {
            std_chrono___zone_rule_change {
                kind: ('M' as i8),
                month: 0,
                week: 0,
                day: 0,
                time: 7200_i64,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(176)]
pub struct std_chrono___zone_rule {
    #[offset(0)]
    pub is_valid: bool,
    #[offset(1)]
    pub has_summer: bool,
    #[offset(8)]
    #[byte_size(32)]
    pub standard_name: Vec<i8>,
    #[offset(40)]
    #[byte_size(32)]
    pub summer_name: Vec<i8>,
    #[offset(72)]
    pub standard_offset: i64,
    #[offset(80)]
    pub summer_offset: i64,
    #[offset(88)]
    #[byte_size(24)]
    pub start: std_chrono___zone_rule_change,
    #[offset(112)]
    #[byte_size(24)]
    pub stop: std_chrono___zone_rule_change,
    #[offset(136)]
    #[byte_size(32)]
    text_: Vec<i8>,
    #[offset(168)]
    at_: usize,
}
impl std_chrono___zone_rule {
    pub fn constructor_1(this: Ptr<Self>, text: LvalueRef<Const<Vec<i8>>>) {
        let text = text.const_cast();
        field!(this, is_valid).write(false);
        field!(this, has_summer).write(false);
        field!(this, standard_name).write(vec![0]);
        field!(this, summer_name).write(vec![0]);
        field!(this, standard_offset).write(0_i64);
        field!(this, summer_offset).write(0_i64);
        field!(this, start).write(<std_chrono___zone_rule_change>::default());
        field!(this, stop).write(<std_chrono___zone_rule_change>::default());
        field!(this, text_).write((*text.upgrade().deref()).clone());
        field!(this, at_).write(0_usize);
        if ((*this.upgrade().deref()).text_).len() <= 1 {
            return;
        }
        {
            temporary!(__tmp_309: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                field!(this, standard_name).write(
                    (temporary!(__tmp_309, {
                        std_chrono___zone_rule::name(
                            LvalueRef::bind(this.clone()),
                            __tmp_309.as_pointer(),
                        )
                    }))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                );
            }
        };
        let __rhs = -({ std_chrono___zone_rule::time(LvalueRef::bind(this.clone())) });
        field!(this, standard_offset).write(__rhs);
        field!(this, is_valid).write(true);
        if field!(this, at_).read() == (((*this.upgrade().deref()).text_).len() - 1) {
            return;
        }
        {
            temporary!(__tmp_310: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                field!(this, summer_name).write(
                    (temporary!(__tmp_310, {
                        std_chrono___zone_rule::name(
                            LvalueRef::bind(this.clone()),
                            __tmp_310.as_pointer(),
                        )
                    }))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                );
            }
        };
        let __rhs = if (({ std_chrono___zone_rule::peek(LvalueRef::bind(this.clone())) }) as i32)
            == ((',' as i8) as i32)
        {
            field!(this, standard_offset).read() + 3600_i64
        } else {
            -({ std_chrono___zone_rule::time(LvalueRef::bind(this.clone())) })
        };
        field!(this, summer_offset).write(__rhs);
        let __rhs = { std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), ',' as i8) };
        field!(this, has_summer).write(__rhs);
        if field!(this, has_summer).read() {
            let __rhs = { std_chrono___zone_rule::read_change(LvalueRef::bind(this.clone())) };
            field!(this, start).write(__rhs);
            {
                std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), ',' as i8)
            };
            let __rhs = { std_chrono___zone_rule::read_change(LvalueRef::bind(this.clone())) };
            field!(this, stop).write(__rhs);
        }
    }
    pub fn info(this: LvalueRef<Const<Self>>, __return: Ptr<std_chrono_sys_info>, time: i64) {
        let this = this.const_cast();
        let time: Value<i64> = Rc::new(RefCell::new(time));
        let info: Ptr<std_chrono_sys_info> = __return.clone();
        std_chrono_sys_info::constructor_1(__return.clone());
        let _returned_info = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            temporary!(__tmp_311: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(__tmp_311 = Rc::new(RefCell::new(0)))),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            field!(info, save).write(__rhs)
        };
        if !(field!(this, has_summer).read()) {
            let __rhs = {
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::min ( )
            };
            field!(info, begin).write(__rhs);
            let __rhs = {
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::max ( )
            };
            field!(info, end).write(__rhs);
            let __rhs = {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(field_ptr!(this, standard_offset)),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            field!(info, offset).write(__rhs);
            {
                field!(info, abbrev).write(field!(this, standard_name).cloned());
            };
            _returned_info.release();
            return;
        }
        let mut year: i32 = {
            temporary!(__tmp_316: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_315: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_314: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_313: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_312: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                    __tmp_312 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::year(LvalueRef::bind(temporary!(
                            __tmp_313,
                            std_chrono_year_month_day::constructor_3(
                                __tmp_313.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_314 = Rc::new(RefCell::new({
                                        temporary!(__tmp_315, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__tmp_315.as_pointer(), LvalueRef::bind(temporary!(__tmp_316, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_316.as_pointer(), LvalueRef::bind(time .as_pointer() )) ) )) );
                                        floor_77(LvalueRef::bind(__tmp_315.as_pointer()))
                                    }))
                                ))
                            )
                        )))
                    }))
                )))
            }
        };
        let before: Value<i64> = Rc::new(RefCell::new(-9223372036854775807_i64 - 1_i64));
        let after: Value<i64> = Rc::new(RefCell::new(9223372036854775807_i64));
        let mut is_summer: bool = false;
        {
            let mut y: i32 = year - 1;
            'loop_: while y <= (year + 1) {
                'for_body: {
                    let mut first: i64 = {
                        temporary!(__tmp_321: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_320: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_319: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_318: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_317: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                                temporary!(
                                    __tmp_317 = Rc::new(RefCell::new({
                                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_318 = Rc::new(RefCell::new(  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_319 = Rc::new(RefCell::new(  { temporary!(__tmp_320 = Rc::new(RefCell::new(  { temporary!(__tmp_321, std_chrono_year::constructor_2(__tmp_321.as_pointer(), y ) ); operator_div_132 ( LvalueRef ::bind ( __tmp_321.as_pointer() ) , LvalueRef ::bind ( January_141.with(|v| v.as_pointer()) ) , ) }   ))); operator_div_134 ( LvalueRef ::bind ( __tmp_320.as_pointer() ) , 1 , ) }   )))) , ) }   )))) , )
                                    }))
                                ),
                            ))
                        }) * 86400_i64
                    };
                    let mut starts: i64 = (first
                        + ({
                            std_chrono___zone_rule_change::seconds_in(
                                LvalueRef::bind(field_ptr!(this, start)),
                                y,
                            )
                        }))
                        - field!(this, standard_offset).read();
                    let mut stops: i64 = (first
                        + ({
                            std_chrono___zone_rule_change::seconds_in(
                                LvalueRef::bind(field_ptr!(this, stop)),
                                y,
                            )
                        }))
                        - field!(this, summer_offset).read();
                    let mut starts_later: bool = starts > stops;
                    {
                        let mut i: i32 = 0;
                        'loop_: while i < 2 {
                            'for_body: {
                                let mut to_summer: bool =
                                    ((i == 1) as i32) == (starts_later as i32);
                                let mut at: i64 = if to_summer { starts } else { stops };
                                if at <= (*time.borrow()) {
                                    (*before.borrow_mut()) = at;
                                    is_summer = to_summer;
                                } else if at < (*after.borrow()) {
                                    (*after.borrow_mut()) = at;
                                }
                            }
                            i.prefix_inc();
                        }
                    }
                }
                y.prefix_inc();
            }
        }
        {
            temporary!(__tmp_322: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_322, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_322.as_pointer(), LvalueRef::bind(before .as_pointer() )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            field!(info, begin).write(__rhs)
        };
        {
            temporary!(__tmp_323: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_323, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_323.as_pointer(), LvalueRef::bind(after .as_pointer() )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            field!(info, end).write(__rhs)
        };
        let __rhs = {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(if is_summer {
                    field_ptr!(this, summer_offset)
                } else {
                    field_ptr!(this, standard_offset)
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        field!(info, offset).write(__rhs);
        {
            field!(info, abbrev).write({
                if is_summer {
                    ((*this.upgrade().deref()).summer_name).clone()
                } else {
                    ((*this.upgrade().deref()).standard_name).clone()
                }
            });
        };
        if is_summer {
            {
                temporary!(__tmp_325: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_324: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = {
                    temporary!(
                        __tmp_324,
                        std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                            __tmp_324.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_325 = Rc::new(RefCell::new(
                                    field!(this, summer_offset).read()
                                        - field!(this, standard_offset).read()
                                ))
                            ))
                        )
                    );
                    duration_cast_49(LvalueRef::bind(__tmp_324.as_pointer()))
                };
                field!(info, save).write(__rhs)
            };
        }
        _returned_info.release();
        return;
    }
    fn peek(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return if field!(this, at_).read() < (((*this.upgrade().deref()).text_).len() - 1) {
            vec_elem!(this, text_, field!(this, at_).read()).read()
        } else {
            '\0' as i8
        };
    }
    fn next(this: LvalueRef<Self>, mut c: i8) -> bool {
        let this = this.as_pointer();
        if (({ std_chrono___zone_rule::peek(LvalueRef::bind(this.clone())) }) as i32) != (c as i32)
        {
            return false;
        }
        field!(this, at_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return true;
    }
    fn name(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        let name: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_name = DestroyGuard::new(&name);
        if { std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), '<' as i8) } {
            'loop_: while (field!(this, at_).read() < (((*this.upgrade().deref()).text_).len() - 1))
                && (!({ std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), '>' as i8) }))
            {
                {
                    let mut __tmp_326 = {
                        vec_elem!(
                            this,
                            text_,
                            field!(this, at_).with_mut(|__v| __v.postfix_inc())
                        )
                        .read()
                    };
                    (*name.borrow_mut()).append_chars(&[__tmp_326]);
                };
            }
            __return.write((*name.borrow_mut()).take_chars());
            return;
        }
        'loop_: while (((({ std_chrono___zone_rule::peek(LvalueRef::bind(this.clone())) }) as i32)
            >= (('a' as i8) as i32))
            && ((({ std_chrono___zone_rule::peek(LvalueRef::bind(this.clone())) }) as i32)
                <= (('z' as i8) as i32)))
            || (((({ std_chrono___zone_rule::peek(LvalueRef::bind(this.clone())) }) as i32)
                >= (('A' as i8) as i32))
                && ((({ std_chrono___zone_rule::peek(LvalueRef::bind(this.clone())) }) as i32)
                    <= (('Z' as i8) as i32)))
        {
            {
                let mut __tmp_327 = {
                    vec_elem!(
                        this,
                        text_,
                        field!(this, at_).with_mut(|__v| __v.postfix_inc())
                    )
                    .read()
                };
                (*name.borrow_mut()).append_chars(&[__tmp_327]);
            };
        }
        __return.write((*name.borrow_mut()).take_chars());
        return;
    }
    fn number(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut n: i32 = 0;
        'loop_: while ((({ std_chrono___zone_rule::peek(LvalueRef::bind(this.clone())) }) as i32)
            >= (('0' as i8) as i32))
            && ((({ std_chrono___zone_rule::peek(LvalueRef::bind(this.clone())) }) as i32)
                <= (('9' as i8) as i32))
        {
            n = (n * 10)
                + (((vec_elem!(
                    this,
                    text_,
                    field!(this, at_).with_mut(|__v| __v.postfix_inc())
                )
                .read()) as i32)
                    - (('0' as i8) as i32));
        }
        return n;
    }
    fn time(this: LvalueRef<Self>) -> i64 {
        let this = this.as_pointer();
        let mut negative: bool =
            { std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), '-' as i8) };
        if !(negative) {
            {
                std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), '+' as i8)
            };
        }
        let mut seconds: i64 =
            (({ std_chrono___zone_rule::number(LvalueRef::bind(this.clone())) }) as i64) * 3600_i64;
        if { std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), ':' as i8) } {
            seconds +=
                (({ std_chrono___zone_rule::number(LvalueRef::bind(this.clone())) }) * 60) as i64;
            if { std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), ':' as i8) } {
                seconds +=
                    ({ std_chrono___zone_rule::number(LvalueRef::bind(this.clone())) }) as i64;
            }
        }
        return if negative { -seconds } else { seconds };
    }
    fn read_change(this: LvalueRef<Self>) -> std_chrono___zone_rule_change {
        let this = this.as_pointer();
        let mut c: std_chrono___zone_rule_change = <std_chrono___zone_rule_change>::default();
        if { std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), 'M' as i8) } {
            c.month = { std_chrono___zone_rule::number(LvalueRef::bind(this.clone())) };
            {
                std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), '.' as i8)
            };
            c.week = { std_chrono___zone_rule::number(LvalueRef::bind(this.clone())) };
            {
                std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), '.' as i8)
            };
            c.day = { std_chrono___zone_rule::number(LvalueRef::bind(this.clone())) };
        } else {
            c.kind = if { std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), 'J' as i8) } {
                'J' as i8
            } else {
                'n' as i8
            };
            c.day = { std_chrono___zone_rule::number(LvalueRef::bind(this.clone())) };
        }
        if { std_chrono___zone_rule::next(LvalueRef::bind(this.clone()), '/' as i8) } {
            c.time = { std_chrono___zone_rule::time(LvalueRef::bind(this.clone())) };
        }
        return c;
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_chrono___zone_rule>) {
        let _a0 = _a0.as_pointer();
        field!(this, is_valid).write({ (*_a0.upgrade().deref()).is_valid });
        field!(this, has_summer).write({ (*_a0.upgrade().deref()).has_summer });
        field!(this, standard_name)
            .write(field!(_a0, standard_name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, summer_name)
            .write(field!(_a0, summer_name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, standard_offset).write({ (*_a0.upgrade().deref()).standard_offset });
        field!(this, summer_offset).write({ (*_a0.upgrade().deref()).summer_offset });
        field!(this, start).write({ (*_a0.upgrade().deref()).start });
        field!(this, stop).write({ (*_a0.upgrade().deref()).stop });
        field!(this, text_)
            .write(field!(_a0, text_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, at_).write({ (*_a0.upgrade().deref()).at_ });
    }
}
pub fn __zone_directory_152() -> Ptr<i8> {
    return Ptr::<i8>::from_string_literal(b"/usr/share/zoneinfo/");
}
pub fn __read_file_153(__return: Ptr<Vec<i8>>, name: LvalueRef<Const<Vec<i8>>>) {
    let name = name.const_cast();
    let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_text = DestroyGuard::new(&text);
    let mut file: Ptr<CFile> = match CFile::open(
        &(name.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    if !(!(file).is_null()) {
        __return.write((*text.borrow_mut()).take_chars());
        return;
    }
    object!(mut chars, CxxVector<i8>, |chars| CxxVector::construct(
        chars,
        (4096_usize,)
    ));
    'loop_: loop {
        let mut n: usize = libcc2rs::c_fread(
            ((chars).data()).to_any(),
            1_usize,
            (chars).size(),
            (file).clone(),
        );
        if !(n != 0) {
            break;
        }
        {
            let mut __tmp_328 = { (chars).data() };
            let __s = (__tmp_328).with_slice(n, |__s| __s.to_vec());
            (*text.borrow_mut()).append_chars(&__s);
        };
    }
    libcc2rs::c_fclose((file).clone());
    __return.write((*text.borrow_mut()).take_chars());
    return;
}
pub fn operator_eq_154(
    a: LvalueRef<Const<std_chrono_time_zone>>,
    b: LvalueRef<Const<std_chrono_time_zone>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (&(*a.upgrade().deref()).name_) == (&(*b.upgrade().deref()).name_);
}
pub fn operator_cmp_155(
    a: LvalueRef<Const<std_chrono_time_zone>>,
    b: LvalueRef<Const<std_chrono_time_zone>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return StrongOrdering::from(
        ((*a.upgrade().deref()).name_).compare_chars(((*b.upgrade().deref()).name_).chars()),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_chrono_time_zone_period {
    #[offset(0)]
    pub begin: i64,
    #[offset(8)]
    pub offset: i64,
    #[offset(16)]
    pub save: i64,
    #[offset(24)]
    #[byte_size(32)]
    pub name: Vec<i8>,
}
impl std_chrono_time_zone_period {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_chrono_time_zone_period>) {
        let _a0 = _a0.as_pointer();
        field!(this, begin).write({ (*_a0.upgrade().deref()).begin });
        field!(this, offset).write({ (*_a0.upgrade().deref()).offset });
        field!(this, save).write({ (*_a0.upgrade().deref()).save });
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, begin).write(0_i64);
        field!(this, offset).write(0_i64);
        field!(this, save).write(0_i64);
        field!(this, name).write(vec![0]);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(96)]
pub struct std_chrono_time_zone {
    #[offset(0)]
    #[byte_size(32)]
    name_: Vec<i8>,
    #[offset(32)]
    is_loaded_: bool,
    #[offset(40)]
    #[byte_size(24)]
    periods_: CxxVector<std_chrono_time_zone_period>,
    #[offset(64)]
    #[byte_size(32)]
    rule_: Vec<i8>,
}
impl std_chrono_time_zone {
    pub fn constructor_1(this: Ptr<Self>, name: ParameterObject<Vec<i8>>) {
        let name = name.as_pointer();
        field!(this, name_).write(name.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, is_loaded_).write(false);
        CxxVector::construct(field_ptr!(this, periods_), ());
        field!(this, rule_).write(vec![0]);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std_chrono_time_zone>) {
        let _a0 = _a0.as_pointer();
        field!(this, name_)
            .write(field!(_a0, name_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, is_loaded_).write({ (*_a0.upgrade().deref()).is_loaded_ });
        CxxVector::construct(
            field_ptr!(this, periods_),
            ((field_ptr!(_a0, periods_)).bind_rvalue(),),
        );
        field!(this, rule_)
            .write(field!(_a0, rule_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn name(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return { basic_string_convert_156(LvalueRef::bind(field_ref!(this, name_).as_pointer())) };
    }
    fn __number(data: LvalueRef<Const<Vec<i8>>>, mut at: usize, mut size: usize) -> i64 {
        let data = data.const_cast();
        let mut negative: bool = ((((index!(data, at).read()) as u8) as i32) & 128) != 0;
        let mut n: u64 = if negative { !0_u64 } else { 0_u64 };
        {
            let mut i: usize = 0_usize;
            'loop_: while i < size {
                'for_body: {
                    n = { n << 8 } | { ((index!(data, (at).wrapping_add(i)).read()) as u8) as u64 };
                }
                i.prefix_inc();
            }
        }
        return n as i64;
    }
    fn __load(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        let _ = loading_157.with(|_| ());
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(
                loading_157.with(|v| v.as_pointer())
            ))
        );
        if field!(this, is_loaded_).read() {
            return;
        }
        field!(this, is_loaded_).write(true);
        object!(data, Vec<i8>, |data| {
            temporary!(__tmp_329: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_329 = Rc::new(RefCell::new({
                        let mut __tmp_330 = { { __zone_directory_152() } };
                        let mut __s = (__tmp_330).to_c_bytes();
                        __s.extend_from_slice(&(*this.upgrade().deref()).name_);
                        __s
                    }))
                );
                __read_file_153(data.clone(), LvalueRef::bind(__tmp_329.as_pointer()))
            }
        });
        if {
            temporary!(__tmp_332: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (((*data.borrow()).len() - 1) < 44_usize)
                || (!(match (temporary!(
                    __tmp_332 = Rc::new(RefCell::new({
                        let mut __tmp1 = (*data.borrow())[(0_usize)
                            ..::std::cmp::min(
                                (0_usize).saturating_add(4_usize),
                                (*data.borrow()).len().saturating_sub(1),
                            )]
                            .to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }))
                ),)
                {
                    (__tmp_331,) => (Ptr::<i8>::from_string_literal(b"TZif")).with_c_str(|__s| {
                        (*__tmp_331.upgrade().deref())
                            [..(*__tmp_331.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                }))
        } {
            {
                temporary!(__tmp_333: Value<std_chrono_time_zone_period > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::push_back(
                    (field_ptr!(this, periods_)).bind_lvalue(),
                    (temporary!(
                        __tmp_333 = Rc::new(RefCell::new(std_chrono_time_zone_period {
                            begin: (-9223372036854775807_i64 - 1_i64),
                            offset: 0_i64,
                            save: 0_i64,
                            name: {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"UTC")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                        }))
                    ))
                    .bind_rvalue(),
                )
            };
            return;
        }
        let mut header: usize = 0_usize;
        let mut width: usize = 4_usize;
        if ({ (*data.borrow())[4_usize] } as i32) >= (('2' as i8) as i32) {
            header = {
                std_chrono_time_zone::__end(LvalueRef::bind(data.as_pointer()), 0_usize, 4_usize)
            };
            width = 8_usize;
        }
        let mut times: usize = ({
            std_chrono_time_zone::__number(
                LvalueRef::bind(data.as_pointer()),
                (header).wrapping_add(32_usize),
                4_usize,
            )
        }) as usize;
        let mut types: usize = ({
            std_chrono_time_zone::__number(
                LvalueRef::bind(data.as_pointer()),
                (header).wrapping_add(36_usize),
                4_usize,
            )
        }) as usize;
        let mut at: usize = (header).wrapping_add(44_usize);
        let mut indexes: usize = (at).wrapping_add((times).wrapping_mul(width));
        let mut records: usize = (indexes).wrapping_add(times);
        let mut names: usize = (records).wrapping_add((types).wrapping_mul(6_usize));
        let mut standard: i64 = 0_i64;
        {
            let mut i: usize = 0_usize;
            'loop_: while i <= times {
                'for_body: {
                    let mut type_: usize = if i == 0_usize {
                        0
                    } else {
                        ({ (*data.borrow())[((indexes).wrapping_add(i)).wrapping_sub(1_usize)] }
                            as u8) as i32
                    } as usize;
                    let mut record: usize = (records).wrapping_add((type_).wrapping_mul(6_usize));
                    object!(p, std_chrono_time_zone_period::constructor_1());
                    let __rhs = if i == 0_usize {
                        -9223372036854775807_i64 - 1_i64
                    } else {
                        {
                            std_chrono_time_zone::__number(
                                LvalueRef::bind(data.as_pointer()),
                                (at).wrapping_add(((i).wrapping_sub(1_usize)).wrapping_mul(width)),
                                width,
                            )
                        }
                    };
                    (*p.borrow_mut()).begin = __rhs;
                    let __rhs = {
                        std_chrono_time_zone::__number(
                            LvalueRef::bind(data.as_pointer()),
                            record,
                            4_usize,
                        )
                    };
                    (*p.borrow_mut()).offset = __rhs;
                    let mut is_summer: bool =
                        ({ (*data.borrow())[(record).wrapping_add(4_usize)] } as i32) != 0;
                    if !(is_summer) {
                        standard = { (*p.borrow()).offset };
                    }
                    if is_summer {
                        (*p.borrow_mut()).save = { (*p.borrow()).offset } - standard;
                        {
                            let mut next: usize = i;
                            'loop_: while ({ (*p.borrow()).save } != 3600_i64) && (next < times) {
                                'for_body: {
                                    let mut other: usize = (records).wrapping_add(
                                        (({ (*data.borrow())[(indexes).wrapping_add(next)] } as u8)
                                            as usize)
                                            .wrapping_mul(6_usize as usize),
                                    );
                                    if ({ (*data.borrow())[(other).wrapping_add(4_usize)] } as i32)
                                        == 0
                                    {
                                        let mut save: i64 = { (*p.borrow()).offset }
                                            - ({
                                                std_chrono_time_zone::__number(
                                                    LvalueRef::bind(data.as_pointer()),
                                                    other,
                                                    4_usize,
                                                )
                                            });
                                        (*p.borrow_mut()).save = if (save == 3600_i64)
                                            || ({ (*p.borrow()).save } <= 0_i64)
                                        {
                                            save
                                        } else {
                                            { (*p.borrow()).save }
                                        };
                                        break 'loop_;
                                    }
                                }
                                next.prefix_inc();
                            }
                        }
                        (*p.borrow_mut()).save = if { (*p.borrow()).save } <= 0_i64 {
                            3600_i64
                        } else {
                            { (*p.borrow()).save }
                        };
                    } else {
                        (*p.borrow_mut()).save = 0_i64;
                    }
                    {
                        temporary!(__tmp_334: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            (*p.borrow_mut()).name = (temporary!(
                                __tmp_334 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        ((data.decay()).offset((names) as isize).offset(
                                            (({ (*data.borrow())[(record).wrapping_add(5_usize)] }
                                                as u8)
                                                as i32)
                                                as isize,
                                        ))
                                        .to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            ))
                            .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
                        }
                    };
                    if (i > 0_usize)
                        && (field!({ ((*this.upgrade().deref()).periods_).back() }, offset).read()
                            == { (*p.borrow()).offset })
                        && (field!({ ((*this.upgrade().deref()).periods_).back() }, save).read()
                            == { (*p.borrow()).save })
                        && ((&(*({ ((*this.upgrade().deref()).periods_).back() })
                            .upgrade()
                            .deref())
                        .name)
                            == (&(*p.borrow()).name))
                    {
                        break 'for_body;
                    }
                    if (i > 0_usize) && ({ (*p.borrow()).begin } <= -(1_i64 << 59)) {
                        assign!(*({ ((*this.upgrade().deref()).periods_).back() }) = p);
                        field!({ ((*this.upgrade().deref()).periods_).back() }, begin)
                            .write(-9223372036854775807_i64 - 1_i64);
                        break 'for_body;
                    }
                    CxxVector::push_back(
                        (field_ptr!(this, periods_)).bind_lvalue(),
                        (p.as_pointer()).bind_lvalue_const(),
                    );
                }
                i.prefix_inc();
            }
        }
        if width == 8_usize {
            let mut rule: usize = ({
                std_chrono_time_zone::__end(LvalueRef::bind(data.as_pointer()), header, 8_usize)
            })
            .wrapping_add(1_usize);
            let mut end: usize = (*data.borrow()).find_chars(&['\n' as i8], rule);
            if (rule < ((*data.borrow()).len() - 1)) && (end != usize::MAX) {
                {
                    temporary!(__tmp_335: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        field!(this, rule_).write(
                            (temporary!(
                                __tmp_335 = Rc::new(RefCell::new({
                                    let mut __tmp1 = (*data.borrow())[(rule)
                                        ..::std::cmp::min(
                                            (rule).saturating_add((end).wrapping_sub(rule)),
                                            (*data.borrow()).len().saturating_sub(1),
                                        )]
                                        .to_vec();
                                    __tmp1.push(0);
                                    __tmp1
                                }))
                            ))
                            .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                        );
                    }
                };
            }
        }
    }
    fn __end(data: LvalueRef<Const<Vec<i8>>>, header: usize, mut width: usize) -> usize {
        let data = data.const_cast();
        let header: Value<usize> = Rc::new(RefCell::new(header));
        let count: Value<FnPtr<fn(usize) -> usize>> = Rc::new(RefCell::new(lambda!(
            {
                let data: Ptr<Vec<i8>> = (data).clone();
                let header: Ptr<usize> = header.as_pointer();
            },
            |mut i: usize| -> usize {
                return ({
                    std_chrono_time_zone::__number(
                        LvalueRef::bind((data).clone()),
                        ((header.read()).wrapping_add(20_usize))
                            .wrapping_add((i).wrapping_mul(4_usize)),
                        4_usize,
                    )
                }) as usize;
            }
        )));
        return ((((((((*header.borrow()).wrapping_add(44_usize))
            .wrapping_add(({ (*count.borrow()).call(3_usize) }).wrapping_mul(width)))
        .wrapping_add({ (*count.borrow()).call(3_usize) }))
        .wrapping_add(({ (*count.borrow()).call(4_usize) }).wrapping_mul(6_usize)))
        .wrapping_add({ (*count.borrow()).call(5_usize) }))
        .wrapping_add(
            ({ (*count.borrow()).call(2_usize) }).wrapping_mul((width).wrapping_add(4_usize)),
        ))
        .wrapping_add({ (*count.borrow()).call(1_usize) }))
        .wrapping_add({ (*count.borrow()).call(0_usize) });
    }
    fn __info(this: LvalueRef<Const<Self>>, __return: Ptr<std_chrono_sys_info>, mut time: i64) {
        let this = this.const_cast();
        {
            std_chrono_time_zone::__load(LvalueRef::bind(this.clone()))
        };
        let mut i: usize = (((*this.upgrade().deref()).periods_).size()).wrapping_sub(1_usize);
        'loop_: while (i > 0_usize)
            && (field!({ ((*this.upgrade().deref()).periods_).element(i) }, begin).read() > time)
        {
            i.prefix_dec();
        }
        let found: Ptr<std_chrono_time_zone_period> =
            { ((*this.upgrade().deref()).periods_).element(i) };
        if ((i).wrapping_add(1_usize) == ((*this.upgrade().deref()).periods_).size())
            && (!(((*this.upgrade().deref()).rule_).len() <= 1))
        {
            object!(
                rule,
                std_chrono___zone_rule::constructor_1(LvalueRef::bind(
                    field_ref!(this, rule_).as_pointer()
                ))
            );
            if { (*rule.borrow()).has_summer } {
                let info: Ptr<std_chrono_sys_info> = __return.clone();
                {
                    std_chrono___zone_rule::info(
                        LvalueRef::bind(rule.as_pointer()),
                        __return.clone(),
                        time,
                    )
                };
                let _returned_info = ::libcc2rs::ReturnGuard::new({
                    let __object = __return.clone();
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
                    }
                });
                if {
                    temporary!(__tmp_336: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        {
                            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                temporary!(
                                    __tmp_336 = Rc::new(RefCell::new({
                                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(field_ptr!(info , begin) ) , )
                                    }))
                                ),
                            ))
                        }
                    } < { field!(found, begin).read() })
                } {
                    {
                        temporary!(__tmp_337: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        let __rhs = {
                            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_337, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_337.as_pointer(), LvalueRef::bind(field_ptr!(found , begin) )) ) )) ;
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                        field!(info, begin).write(__rhs)
                    };
                }
                _returned_info.release();
                return;
            }
        }
        let info: Ptr<std_chrono_sys_info> = __return.clone();
        std_chrono_sys_info::constructor_1(__return.clone());
        let _returned_info = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            temporary!(__tmp_338: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = if field!(found, begin).read() == (-9223372036854775807_i64 - 1_i64) {
                {
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::min ( )
                }
            } else {
                {
                    let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_338, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_338.as_pointer(), LvalueRef::bind(field_ptr!(found , begin) )) ) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            field!(info, begin).write(__rhs)
        };
        {
            temporary!(__tmp_339: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = if (i).wrapping_add(1_usize) == ((*this.upgrade().deref()).periods_).size()
            {
                {
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::max ( )
                }
            } else {
                {
                    let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_339, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_339.as_pointer(), LvalueRef::bind(field_ptr!( { ((*this .upgrade().deref()) . periods_ ).element( ( i ) . wrapping_add ( 1_usize )  ) }  , begin) )) ) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            field!(info, end).write(__rhs)
        };
        let __rhs = {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(field_ptr!(found, offset)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        field!(info, offset).write(__rhs);
        {
            temporary!(__tmp_340: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                temporary!(
                    __tmp_340,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                        __tmp_340.as_pointer(),
                        LvalueRef::bind(field_ptr!(found, save))
                    )
                );
                duration_cast_49(LvalueRef::bind(__tmp_340.as_pointer()))
            };
            field!(info, save).write(__rhs)
        };
        {
            field!(info, abbrev).write(field!(found, name).cloned());
        };
        _returned_info.release();
        return;
    }
}
pub fn operator_eq_158(
    a: LvalueRef<Const<std_chrono_time_zone_link>>,
    b: LvalueRef<Const<std_chrono_time_zone_link>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (&(*a.upgrade().deref()).name_) == (&(*b.upgrade().deref()).name_);
}
pub fn operator_cmp_159(
    a: LvalueRef<Const<std_chrono_time_zone_link>>,
    b: LvalueRef<Const<std_chrono_time_zone_link>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return StrongOrdering::from(
        ((*a.upgrade().deref()).name_).compare_chars(((*b.upgrade().deref()).name_).chars()),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(64)]
pub struct std_chrono_time_zone_link {
    #[offset(0)]
    #[byte_size(32)]
    name_: Vec<i8>,
    #[offset(32)]
    #[byte_size(32)]
    target_: Vec<i8>,
}
impl std_chrono_time_zone_link {
    pub fn constructor_1(
        this: Ptr<Self>,
        name: ParameterObject<Vec<i8>>,
        target: ParameterObject<Vec<i8>>,
    ) {
        let name = name.as_pointer();
        let target = target.as_pointer();
        field!(this, name_).write(name.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, target_).write(target.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std_chrono_time_zone_link>) {
        let _a0 = _a0.as_pointer();
        field!(this, name_)
            .write(field!(_a0, name_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, target_)
            .write(field!(_a0, target_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn name(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return { basic_string_convert_156(LvalueRef::bind(field_ref!(this, name_).as_pointer())) };
    }
    pub fn target(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return {
            basic_string_convert_156(LvalueRef::bind(field_ref!(this, target_).as_pointer()))
        };
    }
}
thread_local!(
    static loading_157: Value<std_mutex> = {
        let __static: Value<std_mutex> = Rc::new(RefCell::new({
            let __v: Value<std_mutex> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_mutex::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                loading_157.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let d: Value<std_chrono_year_month_day> = Rc::new(RefCell::new({
        temporary!(__tmp_342: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_341: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_341 = Rc::new(RefCell::new({
                    temporary!(
                        __tmp_342 = Rc::new(RefCell::new({ operator_literal_y_144(2024_u64,) }))
                    );
                    operator_div_133(LvalueRef::bind(__tmp_342.as_pointer()), 2)
                }))
            );
            operator_div_134(LvalueRef::bind(__tmp_341.as_pointer()), 29)
        }
    }));
    let s : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(d .as_pointer() ) , ) }   )) ;
    {
        temporary!(__tmp_343: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%ld %d\n",
            ({
                std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(temporary!(
                    __tmp_343 = Rc::new(RefCell::new({
                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(s .as_pointer() ) , )
                    }))
                )))
            }) as i64,
            ({ std_chrono_year_month_day::ok(LvalueRef::bind(d.as_pointer()),) }) as i32
        )
    };
    object!(e, std_chrono_year_month_day, |e| {
        temporary!(__tmp_346: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_345: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_344: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_chrono_year_month_day::constructor_3(
            e.clone(),
            LvalueRef::bind(temporary!(
                __tmp_344 = Rc::new(RefCell::new({
                    temporary!(
                        __tmp_345,
                        std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                            __tmp_345.as_pointer(),
                            LvalueRef::bind(temporary!(__tmp_346 = Rc::new(RefCell::new(366))))
                        )
                    );
                    operator_add_78(
                        LvalueRef::bind(s.as_pointer()),
                        LvalueRef::bind(__tmp_345.as_pointer()),
                    )
                }))
            )),
        )
    });
    {
        temporary!(__tmp_347: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_348: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_349: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_350: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d-%u-%u %u\n",
            {
                std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                    __tmp_347 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::year(LvalueRef::bind(e.as_pointer()))
                    }))
                )))
            },
            {
                std_chrono_month::to_u32(LvalueRef::bind(temporary!(
                    __tmp_348 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::month(LvalueRef::bind(e.as_pointer()))
                    }))
                )))
            },
            {
                std_chrono_day::to_u32(LvalueRef::bind(temporary!(
                    __tmp_349 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::day(LvalueRef::bind(e.as_pointer()))
                    }))
                )))
            },
            {
                std_chrono_weekday::c_encoding(LvalueRef::bind(temporary!(
                    __tmp_350,
                    std_chrono_weekday::constructor_3(
                        __tmp_350.as_pointer(),
                        LvalueRef::bind(s.as_pointer())
                    )
                )))
            }
        )
    };
    let l: Value<std_chrono_year_month_day_last> = Rc::new(RefCell::new({
        temporary!(__tmp_352: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_351: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_351 = Rc::new(RefCell::new({
                    temporary!(
                        __tmp_352 = Rc::new(RefCell::new({ operator_literal_y_144(2023_u64,) }))
                    );
                    operator_div_132(
                        LvalueRef::bind(__tmp_352.as_pointer()),
                        LvalueRef::bind(February_142.with(|v| v.as_pointer())),
                    )
                }))
            );
            operator_div_135(
                LvalueRef::bind(__tmp_351.as_pointer()),
                last_109.with(|rc| *rc.borrow()),
            )
        }
    }));
    {
        temporary!(__tmp_353: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_354: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_355: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%u %d %d\n",
            {
                std_chrono_day::to_u32(LvalueRef::bind(temporary!(
                    __tmp_353 = Rc::new(RefCell::new({
                        std_chrono_year_month_day_last::day(LvalueRef::bind(l.as_pointer()))
                    }))
                )))
            },
            libcc2rs::is_gt({
                let __object = d.as_pointer();
                temporary!(
                    __tmp_354,
                    std_chrono_year_month_day::constructor_5(
                        __tmp_354.as_pointer(),
                        LvalueRef::bind(l.as_pointer())
                    )
                );
                std_chrono_year_month_day::operator_cmp(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_354.as_pointer()),
                )
            }) as i32,
            ({
                std_chrono_weekday::operator_eq(
                    LvalueRef::bind(temporary!(
                        __tmp_355,
                        std_chrono_weekday::constructor_3(
                            __tmp_355.as_pointer(),
                            LvalueRef::bind(s.as_pointer())
                        )
                    )),
                    LvalueRef::bind(Thursday_143.with(|v| v.as_pointer())),
                )
            }) as i32
        )
    };
    object!(
        h,
        std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___,
        |h| {
            temporary!(__tmp_356: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_357: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::constructor_2(
                h.clone(),
                {
                    temporary!(
                        __tmp_356 = Rc::new(RefCell::new({ operator_literal_s_93(3723_u64,) }))
                    );
                    temporary!(
                        __tmp_357 = Rc::new(RefCell::new({ operator_literal_ms_95(5_u64,) }))
                    );
                    operator_add_56(
                        LvalueRef::bind(__tmp_356.as_pointer()),
                        LvalueRef::bind(__tmp_357.as_pointer()),
                    )
                },
            )
        }
    );
    {
        temporary!(__tmp_358: Value<std_chrono_duration_long__std_ratio_3600__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_359: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_360: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_361: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%ld %ld %ld %ld\n",
            ({
                std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(temporary!(
                    __tmp_358 = Rc::new(RefCell::new({
                        std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::hours(
                            LvalueRef::bind(h.as_pointer()),
                        )
                    }))
                )))
            }) as i64,
            ({
                std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(temporary!(
                    __tmp_359 = Rc::new(RefCell::new({
                        std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::minutes(
                            LvalueRef::bind(h.as_pointer()),
                        )
                    }))
                )))
            }) as i64,
            ({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_360 = Rc::new(RefCell::new({
                        std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::seconds(
                            LvalueRef::bind(h.as_pointer()),
                        )
                    }))
                )))
            }) as i64,
            ({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_361 = Rc::new(RefCell::new({
                        std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::subseconds ( LvalueRef::bind(h .as_pointer() ) , )
                    }))
                )))
            }) as i64
        )
    };
    let t : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_363: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_362: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_362, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__tmp_362.as_pointer(), LvalueRef::bind(temporary!(__tmp_363 = Rc::new(RefCell::new(  { operator_literal_s_93 ( 100000_u64 , ) }   ))) )) ); floor_77 ( LvalueRef ::bind ( __tmp_362.as_pointer() ) , ) }   } )) ;
    {
        temporary!(__tmp_364: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_366: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_365: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%ld %ld\n",
            ({
                std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(temporary!(
                    __tmp_364 = Rc::new(RefCell::new({
                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(t .as_pointer() ) , )
                    }))
                )))
            }) as i64,
            ({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_365 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_366 =
                                Rc::new(RefCell::new({ operator_literal_ms_95(1500_u64,) }))
                        );
                        round_75(LvalueRef::bind(__tmp_366.as_pointer()))
                    }))
                )))
            }) as i64
        )
    };
    let m: Value<std_chrono_year_month_day> = Rc::new(RefCell::new({
        temporary!(__tmp_368: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_367: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_367,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                    __tmp_367.as_pointer(),
                    LvalueRef::bind(temporary!(__tmp_368 = Rc::new(RefCell::new(12))))
                )
            );
            operator_add_116(
                LvalueRef::bind(d.as_pointer()),
                LvalueRef::bind(__tmp_367.as_pointer()),
            )
        }
    }));
    {
        temporary!(__tmp_369: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            {
                std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                    __tmp_369 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::year(LvalueRef::bind(m.as_pointer()))
                    }))
                )))
            },
            ({ std_chrono_year_month_day::ok(LvalueRef::bind(m.as_pointer()),) }) as i32
        )
    };
    let p : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(  { std_chrono_system_clock::from_time_t (  1000 as ::libc::time_t  , ) }   )) ;
    {
        temporary!(__tmp_371: Value<std_chrono_duration_long__std_ratio_3600__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_370: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_373: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_372: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%ld %d\n",
            ({
                temporary!(
                    __tmp_370 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_371 = Rc::new(RefCell::new({ operator_literal_h_91(1_u64,) }))
                        );
                        operator_add_80(
                            LvalueRef::bind(p.as_pointer()),
                            LvalueRef::bind(__tmp_371.as_pointer()),
                        )
                    }))
                );
                std_chrono_system_clock::to_time_t(LvalueRef::bind(__tmp_370.as_pointer()))
            }) as i64,
            libcc2rs::is_lt({
                temporary!(
                    __tmp_372 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_373 = Rc::new(RefCell::new({ operator_literal_ns_96(1_u64,) }))
                        );
                        operator_add_81(
                            LvalueRef::bind(p.as_pointer()),
                            LvalueRef::bind(__tmp_373.as_pointer()),
                        )
                    }))
                );
                operator_cmp_87(
                    LvalueRef::bind(p.as_pointer()),
                    LvalueRef::bind(__tmp_372.as_pointer()),
                )
            }) as i32
        )
    };
    let mi: Value<std_chrono_duration_long__std_ratio_60__1__> =
        Rc::new(RefCell::new({ operator_literal_min_92(90_u64) }));
    {
        temporary!(__tmp_376: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_375: Value<std_chrono_duration_long__std_ratio_3600__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_374: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_374,
                std_chrono_duration_long__std_ratio_60__1__::constructor_4_3(
                    __tmp_374.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_375,
                        std_chrono_duration_long__std_ratio_3600__1__::constructor_3_2(
                            __tmp_375.as_pointer(),
                            LvalueRef::bind(temporary!(__tmp_376 = Rc::new(RefCell::new(1))))
                        )
                    ))
                )
            );
            std_chrono_duration_long__std_ratio_60__1__::operator_rem_assign_18_long(
                LvalueRef::bind(mi.as_pointer()),
                LvalueRef::bind(__tmp_374.as_pointer()),
            )
        }
    };
    printf!(
        b"%ld\n",
        ({ std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(mi.as_pointer()),) })
            as i64
    );
    {
        temporary!(__tmp_378: Value<std_chrono_duration_long_double__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_377: Value<std_chrono_duration_double__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (({
                std_chrono_duration_double__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_377,
                    std_chrono_duration_double__std_ratio_1__1000__::constructor_4_2(
                        __tmp_377.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_378 = Rc::new(RefCell::new({ operator_literal_s_94(1.5_f64,) }))
                        ))
                    )
                )))
            }) == 1500_f64) as i32
        )
    };
    0
}
pub fn allocator_operator_EqualEqual_160(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_period>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_period>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_161(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_time_zone>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_time_zone>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_162(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_link>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_link>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_163(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_leap_second>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_leap_second>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn basic_string_convert_156(
    self_: LvalueRef<Const<Vec<i8>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.const_cast();
    return {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            __v.as_pointer(),
            self_.decay(),
            { (*self_.upgrade().deref()).len() - 1 },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn char_traits_eq_99(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_98(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { ((a.read()) as u8) as i32 } < { ((b.read()) as u8) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_chrono_time_zone
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt({
            operator_cmp_155(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_chrono_time_zone_link
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt({
            operator_cmp_159(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_chrono_leap_second {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_chrono_time_zone_period {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_chrono_time_zone_period::constructor_3(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_chrono_time_zone_period {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_chrono_leap_second {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_chrono_time_zone {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_chrono_time_zone::constructor_2(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_chrono_time_zone_link {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_chrono_time_zone_link::constructor_2(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = num_0.with(|_| ());
    let _ = den_2.with(|_| ());
    let _ = num_4.with(|_| ());
    let _ = den_5.with(|_| ());
    let _ = num_7.with(|_| ());
    let _ = den_8.with(|_| ());
    let _ = num_9.with(|_| ());
    let _ = den_10.with(|_| ());
    let _ = num_11.with(|_| ());
    let _ = den_12.with(|_| ());
    let _ = num_13.with(|_| ());
    let _ = den_14.with(|_| ());
    let _ = num_15.with(|_| ());
    let _ = den_16.with(|_| ());
    let _ = num_17.with(|_| ());
    let _ = den_18.with(|_| ());
    let _ = num_19.with(|_| ());
    let _ = den_20.with(|_| ());
    let _ = num_22.with(|_| ());
    let _ = den_23.with(|_| ());
    let _ = num_25.with(|_| ());
    let _ = den_26.with(|_| ());
    let _ = num_28.with(|_| ());
    let _ = den_29.with(|_| ());
    let _ = num_30.with(|_| ());
    let _ = den_31.with(|_| ());
    let _ = num_33.with(|_| ());
    let _ = den_34.with(|_| ());
    let _ = num_35.with(|_| ());
    let _ = den_36.with(|_| ());
    let _ = is_steady_90.with(|_| ());
    let _ = npos_97.with(|_| ());
    let _ = last_109.with(|_| ());
    let _ = fractional_width_140.with(|_| ());
    let _ = January_141.with(|_| ());
    let _ = February_142.with(|_| ());
    let _ = Thursday_143.with(|_| ());
    let _ = unique_149.with(|_| ());
    let _ = nonexistent_150.with(|_| ());
    let _ = ambiguous_151.with(|_| ());
}
