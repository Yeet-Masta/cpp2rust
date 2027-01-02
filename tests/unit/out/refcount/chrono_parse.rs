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
    pub static den_26: Value<i64> = Rc::new(RefCell::new((1440 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__1440_ {}
thread_local!(
    pub static num_28: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_29: Value<i64> = Rc::new(RefCell::new((3600 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__3600_ {}
thread_local!(
    pub static num_31: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_32: Value<i64> = Rc::new(RefCell::new((86400000 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__86400000_ {}
thread_local!(
    pub static num_34: Value<i64> = Rc::new(RefCell::new((60000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_35: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_60000__1_ {}
thread_local!(
    pub static num_36: Value<i64> = Rc::new(RefCell::new((86400000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_37: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_86400000__1_ {}
thread_local!(
    pub static num_38: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_39: Value<i64> = Rc::new(RefCell::new((3600000 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__3600000_ {}
thread_local!(
    pub static num_41: Value<i64> = Rc::new(RefCell::new((3600000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_42: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_3600000__1_ {}
thread_local!(
    pub static num_43: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_44: Value<i64> = Rc::new(RefCell::new((60000 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__60000_ {}
thread_local!(
    pub static __is_ratio_v_46: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_47: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_48: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_49: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_50: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_51: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_52: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_53: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_54: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_55: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_56: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_57: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_58: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_59: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_60: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static ratio_less_v_61: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static ratio_less_v_63: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static ratio_less_v_64: Value<bool> = Rc::new(RefCell::new(false));
);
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
        field!(this, count_).write({ temporary!(__tmp_0: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(  { duration_cast_66 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
            temporary!(__tmp_1: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_1 =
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
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_2: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(  { duration_cast_67 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_3: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(  { duration_cast_68 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_4: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { duration_cast_69 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn constructor_4_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_5: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(  { duration_cast_70 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = field!(other, count_).read();
            field!(this, count_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = field!(other, count_).read();
            field!(this, count_).with_mut(|__v| *__v = *__v - __rhs)
        };
        return LvalueRef::bind((this).clone());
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
        field!(this, count_).write({ temporary!(__tmp_7: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(  { duration_cast_71 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_8: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(  { duration_cast_72 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_9: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(  { duration_cast_73 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = field!(other, count_).read();
            field!(this, count_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = field!(other, count_).read();
            field!(this, count_).with_mut(|__v| *__v = *__v - __rhs)
        };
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
        field!(this, count_).write({ temporary!(__tmp_13: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(  { duration_cast_74 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_86400__1__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = field!(other, count_).read();
            field!(this, count_).with_mut(|__v| *__v = *__v - __rhs)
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
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) -> LvalueRef<
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    > {
        let this = this.as_pointer();
        let d = d.const_cast();
        std_chrono_duration_long__std_ratio_1__1__::operator_sub_assign(
            LvalueRef::bind(field_ptr!(this, since_epoch_)),
            LvalueRef::bind((d).clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn min()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_15: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(  { std_chrono_duration_long__std_ratio_1__1__::min ( ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn max()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_16: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(  { std_chrono_duration_long__std_ratio_1__1__::max ( ) }   ))) )) ;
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
    }    pub fn operator_sub_assign ( this: LvalueRef<Self> , d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__ >>, ) -> LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >{
        let this = this.as_pointer();
        let d = d.const_cast();
        std_chrono_duration_long__std_ratio_86400__1__::operator_sub_assign(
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
pub struct std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ {
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ {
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
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, since_epoch_).write({ std_chrono_duration_long__std_ratio_1__1000__::zero() });
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) {
        let d = d.const_cast();
        field!(this, since_epoch_).write(d.read());
    }
    pub fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1000__ {
        let this = this.const_cast();
        return field!(this, since_epoch_).read();
    }    pub fn operator_sub_assign ( this: LvalueRef<Self> , d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__ >>, ) -> LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >{
        let this = this.as_pointer();
        let d = d.const_cast();
        std_chrono_duration_long__std_ratio_1__1000__::operator_sub_assign(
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
pub struct std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000__,
}
impl std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, since_epoch_).write({ std_chrono_duration_long__std_ratio_1__1000__::zero() });
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    ) {
        let d = d.const_cast();
        field!(this, since_epoch_).write(d.read());
    }
    pub fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1000__ {
        let this = this.const_cast();
        return field!(this, since_epoch_).read();
    }
}
thread_local!(
    pub static treat_as_floating_point_v_75: Value<bool> = Rc::new(RefCell::new(false));
);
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
pub fn duration_cast_76(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_17: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_17 = Rc::new(RefCell::new(if (1000000000 as i64) == 1_i64 {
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
pub fn duration_cast_66(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_18: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_18 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_74(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_19: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_19 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_71(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_20: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_20 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_72(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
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
pub fn duration_cast_77(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_22: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_22 = Rc::new(RefCell::new(if (86400 as i64) == 1_i64 {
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
pub fn duration_cast_78(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_23: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_23 = Rc::new(RefCell::new(if (60 as i64) == 1_i64 {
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
pub fn duration_cast_79(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_3600__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_24: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_3600__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_24 = Rc::new(RefCell::new(if (3600 as i64) == 1_i64 {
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
                            } / { (3600 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1 as i64) as i64 })
                            } / { (3600 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_73(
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
pub fn duration_cast_80(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_26: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_26 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1__::count(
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
pub fn duration_cast_70(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_27: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_27 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_67(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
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
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (86400000 as i64) as i64 })
                    } else {
                        if (86400000 as i64) == 1_i64 {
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
                                } * { (86400000 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_81(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_29: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_29 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_68(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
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
pub fn duration_cast_82(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_31: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_31 = Rc::new(RefCell::new(if (86400000 as i64) == 1_i64 {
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
                            } / { (86400000 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1 as i64) as i64 })
                            } / { (86400000 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_83(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_3600__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_32: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_3600__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_32 = Rc::new(RefCell::new(if (3600000 as i64) == 1_i64 {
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
pub fn duration_cast_69(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_33: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_33 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_84(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_34: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_34 = Rc::new(RefCell::new(if (60000 as i64) == 1_i64 {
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
pub fn duration_cast_85(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_35: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_35 = Rc::new(RefCell::new(if (1000 as i64) == 1_i64 {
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
pub fn duration_cast_86(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_36: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_36 = Rc::new(RefCell::new(if (1440 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                    (d).clone(),
                                ))
                            }) as i64
                        } * { (1 as i64) as i64 })
                    } else {
                        if (1 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_60__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1440 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_60__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1 as i64) as i64 })
                            } / { (1440 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_87(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_37: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_37 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (1 as i64) as i64 })
                    } else {
                        if (1 as i64) == 1_i64 {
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
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000__ {}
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
pub fn operator_add_88(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_39: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_38 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_39 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_40 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_add_89(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_42: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_41 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_42 = Rc::new(RefCell::new(a.read()))),
                                ))
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_43 = Rc::new(RefCell::new(b.read()))),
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
pub fn operator_add_90(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_45: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_44 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_45, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(__tmp_45.as_pointer(), LvalueRef::bind((a ).clone() )) )) , )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_46 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_add_91(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_48: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_47 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_48 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count(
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
pub fn operator_add_92(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_51: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_50 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(
                                        __tmp_51,
                                        std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                                            __tmp_51.as_pointer(),
                                            LvalueRef::bind((a).clone())
                                        )
                                    ),
                                ))
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_52 = Rc::new(RefCell::new(b.read()))),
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
pub fn operator_sub_93(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_54: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_53 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_54 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_55 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_sub_94(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_57: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_58: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_56 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_57 = Rc::new(RefCell::new(a.read()))),
                                ))
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_58 = Rc::new(RefCell::new(b.read()))),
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
pub fn operator_sub_95(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_60: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_59 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_60 = Rc::new(RefCell::new(a.read()))),
                                ))
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(
                                        __tmp_61,
                                        std_chrono_duration_long__std_ratio_1__1__::constructor_4_5(
                                            __tmp_61.as_pointer(),
                                            LvalueRef::bind((b).clone())
                                        )
                                    ),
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
pub fn operator_sub_96(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_63: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_62 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_63 = Rc::new(RefCell::new(a.read()))),
                                ))
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(
                                        __tmp_64,
                                        std_chrono_duration_long__std_ratio_1__1__::constructor_4_3(
                                            __tmp_64.as_pointer(),
                                            LvalueRef::bind((b).clone())
                                        )
                                    ),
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
pub fn operator_sub_97(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_66: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_65 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_66 = Rc::new(RefCell::new(a.read()))),
                                ))
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(
                                        __tmp_67,
                                        std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                                            __tmp_67.as_pointer(),
                                            LvalueRef::bind((b).clone())
                                        )
                                    ),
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
pub fn operator_sub_98(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_69: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_70: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_68: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_68 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_69 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_70, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(__tmp_70.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_99(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_72: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_71 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_72 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_73, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_4(__tmp_73.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_100(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_75: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_74 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_75 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_76, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_5(__tmp_76.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_101(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_78: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_79: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_77 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_78 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_79, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_3(__tmp_79.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_eq_102(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_80: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            {
                std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(temporary!(
                    __tmp_80 = Rc::new(RefCell::new(a.read()))
                )))
            }
        } == {
            {
                std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(temporary!(
                    __tmp_81 = Rc::new(RefCell::new(b.read()))
                )))
            }
        })
    };
}
pub fn operator_cmp_103(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_82: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_83: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_82 = Rc::new(RefCell::new(a.read()))
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_83 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_104(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_84: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_85: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_84,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                        __tmp_84.as_pointer(),
                        LvalueRef::bind((a).clone())
                    )
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_85 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_105(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_86: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_87: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_86,
                    std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                        __tmp_86.as_pointer(),
                        LvalueRef::bind((a).clone())
                    )
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_87 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_106(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_88: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_89: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_88 = Rc::new(RefCell::new(a.read()))
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_89 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_107(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_90: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_91: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(temporary!(
                    __tmp_90 = Rc::new(RefCell::new(a.read()))
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(temporary!(
                    __tmp_91 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn floor_108(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_86400__1__> = Rc::new(RefCell::new({
        duration_cast_77(LvalueRef::bind((d).clone()))
    }));
    if libcc2rs::is_gt({
        operator_cmp_104(
            LvalueRef::bind(t.as_pointer()),
            LvalueRef::bind((d).clone()),
        )
    }) {
        return {
            temporary!(__tmp_92: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_92 = Rc::new(RefCell::new(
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
pub fn floor_109(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_86400__1__> = Rc::new(RefCell::new({
        duration_cast_82(LvalueRef::bind((d).clone()))
    }));
    if libcc2rs::is_gt({
        operator_cmp_105(
            LvalueRef::bind(t.as_pointer()),
            LvalueRef::bind((d).clone()),
        )
    }) {
        return {
            temporary!(__tmp_93: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_93 = Rc::new(RefCell::new(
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
pub fn floor_110(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_86400__1__> = Rc::new(RefCell::new({
        duration_cast_87(LvalueRef::bind((d).clone()))
    }));
    if libcc2rs::is_gt({
        operator_cmp_107(
            LvalueRef::bind(t.as_pointer()),
            LvalueRef::bind((d).clone()),
        )
    }) {
        return {
            temporary!(__tmp_94: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_94 = Rc::new(RefCell::new(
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
pub fn abs_111(
    d: std_chrono_duration_long__std_ratio_1__1__,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d: Value<std_chrono_duration_long__std_ratio_1__1__> = Rc::new(RefCell::new(d));
    return {
        temporary!(__tmp_96: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_95: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            libcc2rs::is_gteq({
                temporary!(
                    __tmp_95 = Rc::new(RefCell::new({
                        std_chrono_duration_long__std_ratio_1__1__::zero()
                    }))
                );
                operator_cmp_103(
                    LvalueRef::bind(d.as_pointer()),
                    LvalueRef::bind(__tmp_95.as_pointer()),
                )
            })
        } {
            *d.borrow()
        } else {
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_96 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    d.as_pointer(),
                                ))
                            })
                        ))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    };
}
pub fn abs_112(
    d: std_chrono_duration_long__std_ratio_1__1000__,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new(d));
    return {
        temporary!(__tmp_98: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_97: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            libcc2rs::is_gteq({
                temporary!(
                    __tmp_97 = Rc::new(RefCell::new({
                        std_chrono_duration_long__std_ratio_1__1000__::zero()
                    }))
                );
                operator_cmp_106(
                    LvalueRef::bind(d.as_pointer()),
                    LvalueRef::bind(__tmp_97.as_pointer()),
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
                        __tmp_98 = Rc::new(RefCell::new(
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
pub fn time_point_cast_113(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___ >>,
) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___ {
    let t = t.const_cast();
    return {
        temporary!(__tmp_100: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_99: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_99 = Rc::new(RefCell::new(  { temporary!(__tmp_100 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); duration_cast_81 ( LvalueRef ::bind ( __tmp_100.as_pointer() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn time_point_cast_114(
    t: LvalueRef<
        Const<
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
        >,
    >,
) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ {
    let t = t.const_cast();
    return {
        temporary!(__tmp_102: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_101: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_101 = Rc::new(RefCell::new(  { temporary!(__tmp_102 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); duration_cast_80 ( LvalueRef ::bind ( __tmp_102.as_pointer() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn time_point_cast_115(
    t: LvalueRef<
        Const<
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
        >,
    >,
) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ {
    let t = t.const_cast();
    return {
        temporary!(__tmp_104: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_103: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_103 = Rc::new(RefCell::new(  { temporary!(__tmp_104 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); duration_cast_77 ( LvalueRef ::bind ( __tmp_104.as_pointer() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_116(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_106: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_105: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_105 = Rc::new(RefCell::new(  { temporary!(__tmp_106 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_add_88 ( LvalueRef ::bind ( __tmp_106.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_117(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___ {
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_108: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_107: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_107 = Rc::new(RefCell::new(  { temporary!(__tmp_108 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_add_90 ( LvalueRef ::bind ( __tmp_108.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_118(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ {
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_110: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_109: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_109 = Rc::new(RefCell::new(  { temporary!(__tmp_110 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_add_92 ( LvalueRef ::bind ( __tmp_110.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_119(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_112: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_111: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_111 = Rc::new(RefCell::new(  { temporary!(__tmp_112 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_sub_93 ( LvalueRef ::bind ( __tmp_112.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_120(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_113: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_114: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_113 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_114 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_sub_93(
                LvalueRef::bind(__tmp_113.as_pointer()),
                LvalueRef::bind(__tmp_114.as_pointer()),
            )
        }
    };
}
pub fn __read_clock_121(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let time: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_115 = { time.as_pointer() };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw(id)) {
            Ok(__ts) => {
                (__tmp_115).with_mut(|__t| {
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
        temporary!(__tmp_116: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_116 = Rc::new(RefCell::new(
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
    pub static is_steady_122: Value<bool> = Rc::new(RefCell::new(false));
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
            temporary!(__tmp_117: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_117 = Rc::new(RefCell::new(  { __read_clock_121 ( libc::CLOCK_REALTIME , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t = t.const_cast();
        return {
            temporary!(__tmp_119: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_118: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_118 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_119 = Rc::new(RefCell::new({
                                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , )
                            }))
                        );
                        duration_cast_76(LvalueRef::bind(__tmp_119.as_pointer()))
                    }))
                )))
            }) as ::libc::time_t
        };
    }    pub fn from_time_t ( t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let t: Value<::libc::time_t> = Rc::new(RefCell::new(t));
        return {
            temporary!(__tmp_121: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_120: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_120, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_120.as_pointer(), LvalueRef::bind(temporary!(__tmp_121, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_121.as_pointer(), LvalueRef::bind((t .as_pointer() ).reinterpret_cast::<i64 >() )) ) )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
pub fn operator_literal_min_123(mut n: u64) -> std_chrono_duration_long__std_ratio_60__1__ {
    return {
        temporary!(__tmp_122: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_122 = Rc::new(RefCell::new(n as i64)))),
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<Vec<i8>>,
}
impl std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>, container: LvalueRef<Vec<i8>>) {
        let container = container.as_pointer();
        field!(this, container_).write((container).clone());
    }    pub fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<i8 >>, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let mut __tmp_123 = { field!(this, container_).cloned() };
            let mut __tmp_124 = { value.read() };
            __tmp_123.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_124);
                (*__b0).push(0)
            })
        };
        return LvalueRef::bind((this).clone());
    }    pub fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_pointer();
        return (*this.upgrade().deref()).clone();
    }
}
impl IteratorTraits
    for std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub fn back_inserter_124(
    container: LvalueRef<Vec<i8>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__v.as_pointer(), LvalueRef::bind((container ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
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
thread_local!(
    pub static in_place_index_125: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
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
pub fn operator_eq_126(
    _a0: LvalueRef<Const<std_to_chars_result>>,
    _a1: LvalueRef<Const<std_to_chars_result>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return ({ field!(_a0, ptr).cloned() } == { field!(_a1, ptr).cloned() })
        && ({ field!(_a0, ec).read() } == { field!(_a1, ec).read() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std_to_chars_result {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<i8>,
    #[offset(8)]
    #[byte_size(4)]
    pub ec: std_errc,
}
pub type std_chars_format = i32;
pub const std_chars_format_scientific: std_chars_format = 1;
pub const std_chars_format_fixed: std_chars_format = 2;
pub const std_chars_format_hex: std_chars_format = 4;
pub const std_chars_format_general: std_chars_format = 3;
pub fn to_chars_127(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: i32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [i8; 33] = [0_i8; 33];
    let mut size: i32 = 0;
    let mut negative: bool = value < 0;
    let mut __do_while = true;
    'loop_: while __do_while || (value != 0) {
        __do_while = false;
        let mut digit: i32 = value % base;
        if digit < 0 {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if digit < 10 {
            (('0' as i8) as i32) + digit
        } else {
            ((('a' as i8) as i32) + digit) - 10
        } as i8;
        value = (value / base) as i32;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as i8;
    }
    if { ((last).clone() - (first).clone()) as i64 } < { size as i64 } {
        return std_to_chars_result {
            ptr: (last).clone(),
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while size > 0 {
        first
            .postfix_inc()
            .write(digits[(*size.prefix_dec()) as usize]);
    }
    return std_to_chars_result {
        ptr: (first).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn __charconv_parse_128(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f32) -> f32 {
    return libcc2rs::c_strtof((s).clone(), (end).clone());
}
pub fn __charconv_parse_129(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f64) -> f64 {
    return libcc2rs::c_strtod((s).clone(), (end).clone());
}
pub fn __charconv_parse_130(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f64) -> f64 {
    return libcc2rs::c_strtod((s).clone(), (end).clone());
}
pub fn __charconv_print_131(
    mut s: Ptr<i8>,
    mut n: usize,
    mut format: i8,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        '%' as i8, '.' as i8, '*' as i8, format, '\0' as i8,
    ])));
    return {
        let __b = (spec.decay()).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
            )
        });
        if (n) > 0 {
            let __n = ::std::cmp::min(__b.len(), (n) - 1);
            (s).write_c_bytes(&__b[..__n]);
            elem!(s, __n).write(0);
        }
        __b.len() as i32
    };
}
pub fn __charconv_print_132(
    mut s: Ptr<i8>,
    mut n: usize,
    mut format: i8,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        '%' as i8, '.' as i8, '*' as i8, 'L' as i8, format, '\0' as i8,
    ])));
    return {
        let __b = (spec.decay()).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
            )
        });
        if (n) > 0 {
            let __n = ::std::cmp::min(__b.len(), (n) - 1);
            (s).write_c_bytes(&__b[..__n]);
            elem!(s, __n).write(0);
        }
        __b.len() as i32
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct std___charconv_decimal {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    pub digits: Box<[i8]>,
    #[offset(40)]
    pub size: i32,
    #[offset(44)]
    pub exponent: i32,
}
pub fn __charconv_next_133(mut text: Ptr<i8>) -> bool {
    let mut p: Ptr<i8> = (text).clone();
    'loop_: while ((p.read()) as i32) != (('e' as i8) as i32) {
        p.prefix_inc();
    }
    'loop_: while { (p).clone() } != { (text).clone() } {
        p.prefix_dec();
        if ((p.read()) as i32) == (('.' as i8) as i32) {
            continue 'loop_;
        }
        if ((p.read()) as i32) != (('9' as i8) as i32) {
            p.with_mut(|__v| {
                __v.prefix_inc();
            });
            return true;
        }
        p.write('0' as i8);
    }
    return false;
}
pub fn __charconv_shortest_134(mut value: f32) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let exponent: Value<i32> = Rc::new(RefCell::new(0));
    let mut power: bool = {
        let (__result, __out) = libcc2rs::math::frexpf(value);
        (exponent.as_pointer()).write(__out);
        __result
    } == (0.5_f64 as f32);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    __charconv_print_131(
                        text.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        'e' as i8,
                        precision,
                        value as f64,
                    )
                };
                if (precision >= 36)
                    || (({ __charconv_parse_128(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f32) })
                        == value)
                {
                    break 'loop_;
                }
                if (power)
                    && ({ __charconv_next_133(text.decay()) })
                    && (({ __charconv_parse_128(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f32) })
                        == value)
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: Ptr<i8> = text.decay();
    'loop_: while ((p.read()) as i32) != (('e' as i8) as i32) {
        'for_body: {
            if (((p.read()) as i32) >= (('0' as i8) as i32))
                && (((p.read()) as i32) <= (('9' as i8) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = p.read();
            }
        }
        p.prefix_inc();
    }
    result.exponent = libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 + 1;
    'loop_: while (result.size > 1)
        && ((result.digits[(result.size - 1) as usize] as i32) == (('0' as i8) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub fn __charconv_shortest_135(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let exponent: Value<i32> = Rc::new(RefCell::new(0));
    let mut power: bool = {
        let (__result, __out) = libcc2rs::math::frexp(value);
        (exponent.as_pointer()).write(__out);
        __result
    } == 0.5_f64;
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    __charconv_print_131(
                        text.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        'e' as i8,
                        precision,
                        value as f64,
                    )
                };
                if (precision >= 36)
                    || (({ __charconv_parse_129(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
                if (power)
                    && ({ __charconv_next_133(text.decay()) })
                    && (({ __charconv_parse_129(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: Ptr<i8> = text.decay();
    'loop_: while ((p.read()) as i32) != (('e' as i8) as i32) {
        'for_body: {
            if (((p.read()) as i32) >= (('0' as i8) as i32))
                && (((p.read()) as i32) <= (('9' as i8) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = p.read();
            }
        }
        p.prefix_inc();
    }
    result.exponent = libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 + 1;
    'loop_: while (result.size > 1)
        && ((result.digits[(result.size - 1) as usize] as i32) == (('0' as i8) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub fn __charconv_shortest_136(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let exponent: Value<i32> = Rc::new(RefCell::new(0));
    let mut power: bool = {
        let (__result, __out) = libcc2rs::math::frexp(value);
        (exponent.as_pointer()).write(__out);
        __result
    } == 0.5_f64;
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    __charconv_print_132(
                        text.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        'e' as i8,
                        precision,
                        value as f64,
                    )
                };
                if (precision >= 36)
                    || (({ __charconv_parse_130(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
                if (power)
                    && ({ __charconv_next_133(text.decay()) })
                    && (({ __charconv_parse_130(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: Ptr<i8> = text.decay();
    'loop_: while ((p.read()) as i32) != (('e' as i8) as i32) {
        'for_body: {
            if (((p.read()) as i32) >= (('0' as i8) as i32))
                && (((p.read()) as i32) <= (('9' as i8) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = p.read();
            }
        }
        p.prefix_inc();
    }
    result.exponent = libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 + 1;
    'loop_: while (result.size > 1)
        && ((result.digits[(result.size - 1) as usize] as i32) == (('0' as i8) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct std___charconv_output {
    #[offset(0)]
    #[byte_size(8)]
    pub first: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub last: Ptr<i8>,
    #[offset(16)]
    pub failed: bool,
}
impl std___charconv_output {
    pub fn put_1(this: LvalueRef<Self>, mut c: i8) {
        let this = this.as_pointer();
        if { field!(this, first).cloned() } == { field!(this, last).cloned() } {
            field!(this, failed).write(true);
        } else {
            field!(this, first)
                .with_mut(|__v| __v.postfix_inc())
                .write(c);
        }
    }
    pub fn put_2(this: LvalueRef<Self>, mut s: Ptr<i8>) {
        let this = this.as_pointer();
        'loop_: while ((s.read()) as i32) != (('\0' as i8) as i32) {
            'for_body: {
                {
                    std___charconv_output::put_1(LvalueRef::bind(this.clone()), s.read())
                };
            }
            s.prefix_inc();
        }
    }
    pub fn result(this: LvalueRef<Const<Self>>) -> std_to_chars_result {
        let this = this.const_cast();
        return std_to_chars_result {
            ptr: if field!(this, failed).read() {
                field!(this, last).cloned()
            } else {
                field!(this, first).cloned()
            },
            ec: if field!(this, failed).read() {
                std_errc_value_too_large
            } else {
                <std_errc>::default()
            },
        };
    }
}
pub fn __charconv_put_special_137(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f32>,
) -> bool {
    let out = out.as_pointer();
    let value = value.as_pointer();
    if (value.read()).is_sign_negative() {
        {
            std___charconv_output::put_1(LvalueRef::bind((out).clone()), '-' as i8)
        };
        value.write(-(value.read()));
    }
    if (value.read()).is_nan() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"nan"),
            )
        };
        return true;
    }
    if (value.read()).is_infinite() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        };
        return true;
    }
    return false;
}
pub fn __charconv_put_special_138(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_pointer();
    let value = value.as_pointer();
    if (value.read()).is_sign_negative() {
        {
            std___charconv_output::put_1(LvalueRef::bind((out).clone()), '-' as i8)
        };
        value.write(-(value.read()));
    }
    if (value.read()).is_nan() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"nan"),
            )
        };
        return true;
    }
    if (value.read()).is_infinite() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        };
        return true;
    }
    return false;
}
pub fn __charconv_put_special_139(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_pointer();
    let value = value.as_pointer();
    if (value.read()).is_sign_negative() {
        {
            std___charconv_output::put_1(LvalueRef::bind((out).clone()), '-' as i8)
        };
        value.write(-(value.read()));
    }
    if (value.read()).is_nan() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"nan"),
            )
        };
        return true;
    }
    if (value.read()).is_infinite() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        };
        return true;
    }
    return false;
}
pub fn __charconv_put_exponent_140(
    out: LvalueRef<std___charconv_output>,
    mut letter: i8,
    mut exponent: i32,
    mut min_digits: i32,
) {
    let out = out.as_pointer();
    {
        std___charconv_output::put_1(LvalueRef::bind((out).clone()), letter)
    };
    {
        std___charconv_output::put_1(
            LvalueRef::bind((out).clone()),
            if exponent < 0 { '-' as i8 } else { '+' as i8 },
        )
    };
    let digits: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut end: Ptr<i8> = {
        ({
            to_chars_127(
                digits.decay(),
                digits
                    .decay()
                    .offset((::std::mem::size_of::<[i8; 8]>()) as isize),
                if exponent < 0 { -exponent } else { exponent },
                10,
            )
        })
        .ptr
        .clone()
    };
    if { ((end).clone() - digits.decay()) as i64 } < { min_digits as i64 } {
        {
            std___charconv_output::put_1(LvalueRef::bind((out).clone()), '0' as i8)
        };
    }
    {
        let mut p: Ptr<i8> = digits.decay();
        'loop_: while { (p).clone() } != { (end).clone() } {
            'for_body: {
                {
                    std___charconv_output::put_1(LvalueRef::bind((out).clone()), p.read())
                };
            }
            p.prefix_inc();
        }
    }
}
pub fn __charconv_put_hex_141(
    out: LvalueRef<std___charconv_output>,
    mut value: f32,
    mut precision: i32,
) {
    let out = out.as_pointer();
    let mut scale: i32 = 0;
    if (precision < 0) && (value != 0_f32) && (value < f32::MIN_POSITIVE) {
        scale = 200;
        value = libcc2rs::math::scalbnf(value, scale);
    }
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut format: Ptr<i8> = if false {
        Ptr::<i8>::from_string_literal(b"%La")
    } else {
        Ptr::<i8>::from_string_literal(b"%a")
    };
    let mut p: Ptr<i8> = text.decay();
    let mut exponent: i32 = 0;
    if precision > 40 {
        precision = 40;
    }
    if precision < 0 {
        {
            let mut __tmp_125 = { text.decay() };
            let __b = (format).with_c_bytes(|__fmt| {
                libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value as f64).into()]))
            });
            if (::std::mem::size_of::<[i8; 64]>()) > 0 {
                let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
                (__tmp_125).write_c_bytes(&__b[..__n]);
                elem!(__tmp_125, __n).write(0);
            }
            __b.len() as i32
        };
    } else {
        {
            __charconv_print_131(
                text.decay(),
                ::std::mem::size_of::<[i8; 64]>(),
                'a' as i8,
                precision,
                value as f64,
            )
        };
    }
    if (true) && (precision >= 0) && (value != 0_f32) && (value < f32::MIN_POSITIVE) {
        let mut bits: u32 = (libcc2rs::math::scalbnf(value, 126 + 24)) as u32;
        if precision < 6 {
            let mut unit: u32 = 1_u32 << (4 * (6 - precision));
            let mut rest: u32 = (bits).wrapping_rem(unit);
            bits = { (bits).wrapping_sub(rest) };
            if (rest > (unit).wrapping_div(2_u32))
                || ((rest == (unit).wrapping_div(2_u32))
                    && (((bits).wrapping_div(unit)).wrapping_rem(2_u32) == 1_u32))
            {
                bits = { (bits).wrapping_add(unit) };
            }
        }
        ({
            std___charconv_output::put_1(
                LvalueRef::bind((out).clone()),
                ((('0' as i8) as u32).wrapping_add(bits >> 24)) as i8,
            )
        });
        if precision > 0 {
            {
                std___charconv_output::put_1(LvalueRef::bind((out).clone()), '.' as i8)
            };
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < precision {
                'for_body: {
                    bits = (bits & 16777215_u32) << 4;
                    {
                        std___charconv_output::put_1(
                            LvalueRef::bind((out).clone()),
                            b"0123456789abcdef"[(bits >> 24) as usize] as i8,
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        ({ __charconv_put_exponent_140(LvalueRef::bind((out).clone()), 'p' as i8, -126_i32, 1) });
        return;
    }
    p += 2;
    'loop_: while ((p.read()) as i32) != (('p' as i8) as i32) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind((out).clone()), p.read())
            };
        }
        p.prefix_inc();
    }
    exponent = { libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 } - { scale };
    {
        __charconv_put_exponent_140(LvalueRef::bind((out).clone()), 'p' as i8, exponent, 1)
    };
}
pub fn __charconv_put_hex_142(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_pointer();
    let mut scale: i32 = 0;
    if (precision < 0) && (value != 0_f64) && (value < f64::MIN_POSITIVE) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut format: Ptr<i8> = if false {
        Ptr::<i8>::from_string_literal(b"%La")
    } else {
        Ptr::<i8>::from_string_literal(b"%a")
    };
    let mut p: Ptr<i8> = text.decay();
    let mut exponent: i32 = 0;
    if precision > 40 {
        precision = 40;
    }
    if precision < 0 {
        {
            let mut __tmp_126 = { text.decay() };
            let __b = (format).with_c_bytes(|__fmt| {
                libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value as f64).into()]))
            });
            if (::std::mem::size_of::<[i8; 64]>()) > 0 {
                let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
                (__tmp_126).write_c_bytes(&__b[..__n]);
                elem!(__tmp_126, __n).write(0);
            }
            __b.len() as i32
        };
    } else {
        {
            __charconv_print_131(
                text.decay(),
                ::std::mem::size_of::<[i8; 64]>(),
                'a' as i8,
                precision,
                value as f64,
            )
        };
    }
    {}
    p += 2;
    'loop_: while ((p.read()) as i32) != (('p' as i8) as i32) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind((out).clone()), p.read())
            };
        }
        p.prefix_inc();
    }
    exponent = { libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 } - { scale };
    {
        __charconv_put_exponent_140(LvalueRef::bind((out).clone()), 'p' as i8, exponent, 1)
    };
}
pub fn __charconv_put_hex_143(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_pointer();
    let mut scale: i32 = 0;
    if (precision < 0) && (value != 0_f64) && (value < f64::MIN_POSITIVE) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut format: Ptr<i8> = if true {
        Ptr::<i8>::from_string_literal(b"%La")
    } else {
        Ptr::<i8>::from_string_literal(b"%a")
    };
    let mut p: Ptr<i8> = text.decay();
    let mut exponent: i32 = 0;
    if precision > 40 {
        precision = 40;
    }
    if precision < 0 {
        {
            let mut __tmp_127 = { text.decay() };
            let __b = (format).with_c_bytes(|__fmt| {
                libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value as f64).into()]))
            });
            if (::std::mem::size_of::<[i8; 64]>()) > 0 {
                let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
                (__tmp_127).write_c_bytes(&__b[..__n]);
                elem!(__tmp_127, __n).write(0);
            }
            __b.len() as i32
        };
    } else {
        {
            __charconv_print_132(
                text.decay(),
                ::std::mem::size_of::<[i8; 64]>(),
                'a' as i8,
                precision,
                value as f64,
            )
        };
    }
    {}
    p += 2;
    'loop_: while ((p.read()) as i32) != (('p' as i8) as i32) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind((out).clone()), p.read())
            };
        }
        p.prefix_inc();
    }
    exponent = { libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 } - { scale };
    {
        __charconv_put_exponent_140(LvalueRef::bind((out).clone()), 'p' as i8, exponent, 1)
    };
}
pub fn __charconv_to_chars_144(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f32,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let value: Value<f32> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_137(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_141(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                -1_i32,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    let mut decimal: std___charconv_decimal = { __charconv_shortest_134({ *value.borrow() }) };
    let mut exponent: i32 = if (*value.borrow()) == 0_f32 {
        0
    } else {
        decimal.exponent - 1
    };
    let mut scientific: bool = format == std_chars_format_scientific;
    if (plain) || (format == <std_chars_format>::default()) {
        let mut point: i32 = (decimal.size > 1) as i32;
        let mut with_exponent: i32 = (decimal.size + point)
            + (if (exponent >= 100) || (exponent <= -100_i32) {
                5
            } else {
                4
            });
        let mut without: i32 = if exponent < 0 {
            (decimal.size + 1) - exponent
        } else {
            if (exponent + 1) >= decimal.size {
                exponent + 1
            } else {
                decimal.size + 1
            }
        };
        scientific = with_exponent < without;
    } else if format == std_chars_format_general {
        scientific = (exponent < -4_i32) || (exponent >= 6);
    }
    if scientific {
        {
            std___charconv_output::put_1(
                LvalueRef::bind(out.as_pointer()),
                decimal.digits[(0) as usize],
            )
        };
        if decimal.size > 1 {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '.' as i8)
            };
            {
                let mut i: i32 = 1;
                'loop_: while i < decimal.size {
                    'for_body: {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                decimal.digits[(i) as usize],
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
        }
        ({
            __charconv_put_exponent_140(LvalueRef::bind(out.as_pointer()), 'e' as i8, exponent, 2)
        });
    } else if exponent < 0 {
        {
            std___charconv_output::put_2(
                LvalueRef::bind(out.as_pointer()),
                Ptr::<i8>::from_string_literal(b"0."),
            )
        };
        {
            let mut i: i32 = -1_i32;
            'loop_: while i > exponent {
                'for_body: {
                    {
                        std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
                    };
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    {
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    };
                }
                i.prefix_inc();
            }
        }
    } else if (exponent + 1) > decimal.size {
        let mut size: i32 = {
            __charconv_print_131(Ptr::<i8>::null(), 0_usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        let mut text: Ptr<i8> = Ptr::alloc_array(
            (0..((size + 1) as usize))
                .map(|_| 0_i8)
                .collect::<Box<[i8]>>(),
        );
        {
            __charconv_print_131((text).clone(), (size + 1) as usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        {
            std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone())
        };
        text.delete();
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    if i == (exponent + 1) {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                '.' as i8,
                            )
                        };
                    }
                    ({
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_145(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let value: Value<f64> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_138(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_142(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                -1_i32,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    let mut decimal: std___charconv_decimal = { __charconv_shortest_135({ *value.borrow() }) };
    let mut exponent: i32 = if (*value.borrow()) == 0_f64 {
        0
    } else {
        decimal.exponent - 1
    };
    let mut scientific: bool = format == std_chars_format_scientific;
    if (plain) || (format == <std_chars_format>::default()) {
        let mut point: i32 = (decimal.size > 1) as i32;
        let mut with_exponent: i32 = (decimal.size + point)
            + (if (exponent >= 100) || (exponent <= -100_i32) {
                5
            } else {
                4
            });
        let mut without: i32 = if exponent < 0 {
            (decimal.size + 1) - exponent
        } else {
            if (exponent + 1) >= decimal.size {
                exponent + 1
            } else {
                decimal.size + 1
            }
        };
        scientific = with_exponent < without;
    } else if format == std_chars_format_general {
        scientific = (exponent < -4_i32) || (exponent >= 6);
    }
    if scientific {
        {
            std___charconv_output::put_1(
                LvalueRef::bind(out.as_pointer()),
                decimal.digits[(0) as usize],
            )
        };
        if decimal.size > 1 {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '.' as i8)
            };
            {
                let mut i: i32 = 1;
                'loop_: while i < decimal.size {
                    'for_body: {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                decimal.digits[(i) as usize],
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
        }
        ({
            __charconv_put_exponent_140(LvalueRef::bind(out.as_pointer()), 'e' as i8, exponent, 2)
        });
    } else if exponent < 0 {
        {
            std___charconv_output::put_2(
                LvalueRef::bind(out.as_pointer()),
                Ptr::<i8>::from_string_literal(b"0."),
            )
        };
        {
            let mut i: i32 = -1_i32;
            'loop_: while i > exponent {
                'for_body: {
                    {
                        std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
                    };
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    {
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    };
                }
                i.prefix_inc();
            }
        }
    } else if (exponent + 1) > decimal.size {
        let mut size: i32 = {
            __charconv_print_131(Ptr::<i8>::null(), 0_usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        let mut text: Ptr<i8> = Ptr::alloc_array(
            (0..((size + 1) as usize))
                .map(|_| 0_i8)
                .collect::<Box<[i8]>>(),
        );
        {
            __charconv_print_131((text).clone(), (size + 1) as usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        {
            std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone())
        };
        text.delete();
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    if i == (exponent + 1) {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                '.' as i8,
                            )
                        };
                    }
                    ({
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_146(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let value: Value<f64> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_139(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_143(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                -1_i32,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    let mut decimal: std___charconv_decimal = { __charconv_shortest_136({ *value.borrow() }) };
    let mut exponent: i32 = if (*value.borrow()) == 0_f64 {
        0
    } else {
        decimal.exponent - 1
    };
    let mut scientific: bool = format == std_chars_format_scientific;
    if (plain) || (format == <std_chars_format>::default()) {
        let mut point: i32 = (decimal.size > 1) as i32;
        let mut with_exponent: i32 = (decimal.size + point)
            + (if (exponent >= 100) || (exponent <= -100_i32) {
                5
            } else {
                4
            });
        let mut without: i32 = if exponent < 0 {
            (decimal.size + 1) - exponent
        } else {
            if (exponent + 1) >= decimal.size {
                exponent + 1
            } else {
                decimal.size + 1
            }
        };
        scientific = with_exponent < without;
    } else if format == std_chars_format_general {
        scientific = (exponent < -4_i32) || (exponent >= 6);
    }
    if scientific {
        {
            std___charconv_output::put_1(
                LvalueRef::bind(out.as_pointer()),
                decimal.digits[(0) as usize],
            )
        };
        if decimal.size > 1 {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '.' as i8)
            };
            {
                let mut i: i32 = 1;
                'loop_: while i < decimal.size {
                    'for_body: {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                decimal.digits[(i) as usize],
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
        }
        ({
            __charconv_put_exponent_140(LvalueRef::bind(out.as_pointer()), 'e' as i8, exponent, 2)
        });
    } else if exponent < 0 {
        {
            std___charconv_output::put_2(
                LvalueRef::bind(out.as_pointer()),
                Ptr::<i8>::from_string_literal(b"0."),
            )
        };
        {
            let mut i: i32 = -1_i32;
            'loop_: while i > exponent {
                'for_body: {
                    {
                        std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
                    };
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    {
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    };
                }
                i.prefix_inc();
            }
        }
    } else if (exponent + 1) > decimal.size {
        let mut size: i32 = {
            __charconv_print_132(Ptr::<i8>::null(), 0_usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        let mut text: Ptr<i8> = Ptr::alloc_array(
            (0..((size + 1) as usize))
                .map(|_| 0_i8)
                .collect::<Box<[i8]>>(),
        );
        {
            __charconv_print_132((text).clone(), (size + 1) as usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        {
            std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone())
        };
        text.delete();
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    if i == (exponent + 1) {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                '.' as i8,
                            )
                        };
                    }
                    ({
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_147(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let value: Value<f32> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_137(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_141(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                precision,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if precision < 0 {
        precision = 6;
    };
    let mut letter: i8 = if format == std_chars_format_scientific {
        'e' as i8
    } else {
        if format == std_chars_format_fixed {
            'f' as i8
        } else {
            'g' as i8
        }
    };
    let mut zeros: i32 = 0;
    if precision > 1100 {
        zeros = if (letter as i32) == (('g' as i8) as i32) {
            0
        } else {
            precision - 1100
        };
        precision = 1100;
    }
    let mut size: i32 = {
        __charconv_print_131(Ptr::<i8>::null(), 0_usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((size + 1) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    {
        __charconv_print_131((text).clone(), (size + 1) as usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut p: Ptr<i8> = (text).clone();
    'loop_: while (((p.read()) as i32) != (('\0' as i8) as i32))
        && ((zeros == 0) || (((p.read()) as i32) != (('e' as i8) as i32)))
    {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), p.read())
            };
        }
        p.prefix_inc();
    }
    'loop_: while (zeros > 0) && (!({ (*out.borrow()).failed })) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
            };
        }
        zeros.prefix_dec();
    }
    ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (p).clone()) });
    text.delete();
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_148(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let value: Value<f64> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_138(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_142(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                precision,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if precision < 0 {
        precision = 6;
    };
    let mut letter: i8 = if format == std_chars_format_scientific {
        'e' as i8
    } else {
        if format == std_chars_format_fixed {
            'f' as i8
        } else {
            'g' as i8
        }
    };
    let mut zeros: i32 = 0;
    if precision > 1100 {
        zeros = if (letter as i32) == (('g' as i8) as i32) {
            0
        } else {
            precision - 1100
        };
        precision = 1100;
    }
    let mut size: i32 = {
        __charconv_print_131(Ptr::<i8>::null(), 0_usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((size + 1) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    {
        __charconv_print_131((text).clone(), (size + 1) as usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut p: Ptr<i8> = (text).clone();
    'loop_: while (((p.read()) as i32) != (('\0' as i8) as i32))
        && ((zeros == 0) || (((p.read()) as i32) != (('e' as i8) as i32)))
    {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), p.read())
            };
        }
        p.prefix_inc();
    }
    'loop_: while (zeros > 0) && (!({ (*out.borrow()).failed })) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
            };
        }
        zeros.prefix_dec();
    }
    ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (p).clone()) });
    text.delete();
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_149(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let value: Value<f64> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_139(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_143(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                precision,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if precision < 0 {
        precision = 6;
    };
    let mut letter: i8 = if format == std_chars_format_scientific {
        'e' as i8
    } else {
        if format == std_chars_format_fixed {
            'f' as i8
        } else {
            'g' as i8
        }
    };
    let mut zeros: i32 = 0;
    if precision > 1100 {
        zeros = if (letter as i32) == (('g' as i8) as i32) {
            0
        } else {
            precision - 1100
        };
        precision = 1100;
    }
    let mut size: i32 = {
        __charconv_print_132(Ptr::<i8>::null(), 0_usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((size + 1) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    {
        __charconv_print_132((text).clone(), (size + 1) as usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut p: Ptr<i8> = (text).clone();
    'loop_: while (((p.read()) as i32) != (('\0' as i8) as i32))
        && ((zeros == 0) || (((p.read()) as i32) != (('e' as i8) as i32)))
    {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), p.read())
            };
        }
        p.prefix_inc();
    }
    'loop_: while (zeros > 0) && (!({ (*out.borrow()).failed })) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
            };
        }
        zeros.prefix_dec();
    }
    ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (p).clone()) });
    text.delete();
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn to_chars_150(mut first: Ptr<i8>, mut last: Ptr<i8>, mut value: f32) -> std_to_chars_result {
    return { __charconv_to_chars_144(first, last, value, <std_chars_format>::default(), true) };
}
pub fn to_chars_151(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f32,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return { __charconv_to_chars_144(first, last, value, format, false) };
}
pub fn to_chars_152(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return { __charconv_to_chars_147(first, last, value, format, precision) };
}
pub fn to_chars_153(mut first: Ptr<i8>, mut last: Ptr<i8>, mut value: f64) -> std_to_chars_result {
    return { __charconv_to_chars_145(first, last, value, <std_chars_format>::default(), true) };
}
pub fn to_chars_154(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return { __charconv_to_chars_145(first, last, value, format, false) };
}
pub fn to_chars_155(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return { __charconv_to_chars_148(first, last, value, format, precision) };
}
pub fn to_chars_156(mut first: Ptr<i8>, mut last: Ptr<i8>, mut value: f64) -> std_to_chars_result {
    return { __charconv_to_chars_146(first, last, value, <std_chars_format>::default(), true) };
}
pub fn to_chars_157(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return { __charconv_to_chars_146(first, last, value, format, false) };
}
pub fn to_chars_158(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return { __charconv_to_chars_149(first, last, value, format, precision) };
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
    pub static npos_159: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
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
                        char_traits_lt_160(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_160(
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
                    char_traits_eq_161(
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
            temporary!(__tmp_128: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_128 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_161(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_128.as_pointer()),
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
pub fn operator_eq_162(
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
pub fn operator_eq_163(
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
pub fn operator_cmp_164(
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_monostate {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_format_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
}
impl std_format_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_format_error>(c"St12format_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_format_error>(offset_of_field!(std_format_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_format_error>() {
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
                .derived_ptr::<std_format_error>(offset_of_field!(std_format_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_format_error>(offset_of_field!(std_format_error, __base));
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
impl std_format_error {
    fn delete_virtual(__p: Ptr<std_format_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_format_error {
    fn destroy_virtual(this: LvalueRef<std_format_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_format_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_runtime_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_runtime_error::constructor_2(field_ptr!(this, __base), (what).clone());
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_format_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_format_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_format_error::__VTABLE_0));
    }
}
pub fn __throw_format_error_166(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_format_error as ZeroInitialization>::zero_init());
            std_format_error::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "format_error",
        [
            ("St12format_error", |__p| Box::new(__p)),
            ("St13runtime_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(32)]
pub struct std_basic_format_parse_context_char_ {
    #[offset(0)]
    #[byte_size(8)]
    _M_begin: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    _M_end: Ptr<i8>,
    #[offset(16)]
    _M_next: usize,
    #[offset(24)]
    _M_indexing: i32,
}
impl std_basic_format_parse_context_char_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        format: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: usize,
    ) {
        let format: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(format));
        field!(this, _M_begin).write({
            std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                format.as_pointer(),
            ))
        });
        field!(this, _M_end).write({
            std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                format.as_pointer(),
            ))
        });
        field!(this, _M_next).write(0_usize);
        field!(this, _M_indexing).write(0);
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, _M_begin).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, _M_end).cloned();
    }
    pub fn advance_to(this: LvalueRef<Self>, mut it: Ptr<i8>) {
        let this = this.as_pointer();
        field!(this, _M_begin).write((it).clone());
    }
    pub fn next_arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        {
            std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this.clone()), 1)
        };
        return field!(this, _M_next).with_mut(|__v| __v.postfix_inc());
    }
    pub fn check_arg_id(this: LvalueRef<Self>, mut _a0: usize) {
        let this = this.as_pointer();
        {
            std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this.clone()), 2)
        };
    }
    fn _M_set_indexing(this: LvalueRef<Self>, mut indexing: i32) {
        let this = this.as_pointer();
        if (field!(this, _M_indexing).read() != 0) && (field!(this, _M_indexing).read() != indexing)
        {
            {
                __throw_format_error_166(Ptr::<i8>::from_string_literal(
                    b"format error: conflicting indexing style in format string",
                ))
            };
        }
        field!(this, _M_indexing).write(indexing);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_bool__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___s__,
}
impl std_formatter_bool__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: bool,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        if ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32)
            != (('s' as i8) as i32))
            && ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32) != 0)
        {
            return {
                std___format___integer_formatter_char___s__::_M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) ,   value as u32   , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        object!(
            name,
            std_basic_string_view_char__std_char_traits_char__::constructor_4(if value {
                Ptr::<i8>::from_string_literal(b"true")
            } else {
                Ptr::<i8>::from_string_literal(b"false")
            })
        );
        object!(text, Vec<i8>, |text| {
            temporary!(__tmp_129: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_129 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_167(
                    text.clone(),
                    {
                        std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                            name.as_pointer(),
                        ))
                    },
                    {
                        std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                            name.as_pointer(),
                        ))
                    },
                    LvalueRef::bind(__tmp_129.as_pointer()),
                )
            }
        });
        return {
            std___format___integer_formatter_char___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) ,   { basic_string_convert_168 ( LvalueRef ::bind ( text .as_pointer() ) , ) }   , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_bool__char_ {
    fn default() -> Self {
        {
            std_formatter_bool__char_ {
                __base: <std___format___integer_formatter_char___s__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_char__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___c__,
}
impl std_formatter_char__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: i8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        if ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32)
            == (('c' as i8) as i32))
            || ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32)
                == (('?' as i8) as i32))
            || ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32) == 0)
        {
            return {
                std___format___integer_formatter_char___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , c , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        return {
            std___format___integer_formatter_char___c__::_M_format_value_5_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) ,   c as u8   , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_char__char_ {
    fn default() -> Self {
        {
            std_formatter_char__char_ {
                __base: <std___format___integer_formatter_char___c__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter___int128__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter___int128__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            std___format___integer_formatter_char___d__::_M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter___int128__char_ {
    fn default() -> Self {
        {
            std_formatter___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_unsigned___int128__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter_unsigned___int128__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            std___format___integer_formatter_char___d__::_M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_unsigned___int128__char_ {
    fn default() -> Self {
        {
            std_formatter_unsigned___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_float__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_float__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            std___format___float_formatter_char_::_M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_float__char_ {
    fn default() -> Self {
        {
            std_formatter_float__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_double__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_double__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            std___format___float_formatter_char_::_M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_double__char_ {
    fn default() -> Self {
        {
            std_formatter_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_long_double__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_long_double__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            std___format___float_formatter_char_::_M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_long_double__char_ {
    fn default() -> Self {
        {
            std_formatter_long_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___string_formatter_char_,
}
impl std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        return {
            std___format___string_formatter_char_::format_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(),   { std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(text .as_pointer() ) , ) }   ,   { std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(text .as_pointer() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    fn default() -> Self {
        {
            std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
                __base: <std___format___string_formatter_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_const_void_ptr__char_ {
    #[offset(0)]
    #[byte_size(40)]
    _M_spec: std___format___spec,
}
impl std_formatter_const_void_ptr__char_ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        {
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '0' as i8)
        };
        (*parser.borrow_mut()).spec.zero = __rhs;
        {
            std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                Ptr::<i8>::from_string_literal(b"pP"),
            )
        };
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut pointer: AnyPtr,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..18).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 18]>()) as isize);
        let mut begin: Ptr<i8> = {
            __write_digits_169(
                (end).clone(),
                (pointer.to_int() as u64) as u128,
                16_u32,
                (field!(field!(this, _M_spec), type_).read() as i32) == (('P' as i8) as i32),
            )
        };
        (*begin.prefix_dec()).write(
            if (field!(field!(this, _M_spec), type_).read() as i32) == (('P' as i8) as i32) {
                'X' as i8
            } else {
                'x' as i8
            },
        );
        (*begin.prefix_dec()).write('0' as i8);
        return {
            __write_number_170(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        (((end).clone() - (begin).clone()) as i64) as usize,
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                2_usize,
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
}
impl Default for std_formatter_const_void_ptr__char_ {
    fn default() -> Self {
        {
            std_formatter_const_void_ptr__char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { #[offset(0)] #[byte_size(8)] _M_object : AnyPtr , #[offset(8)] #[byte_size(8)] _M_format : FnPtr<fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,AnyPtr ,)> , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { pub fn format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this = this.const_cast(); let parse = parse.as_pointer(); let context = context.as_pointer();   { field!(this , _M_format).cloned() .call ( LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , field!(this , _M_object).cloned() , ) }   ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { fn default() -> Self { { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : AnyPtr::default() , _M_format : FnPtr::<fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,AnyPtr ,)>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(112)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { #[offset(0)] #[byte_size(4)] _M_kind : std___format___kind , #[offset(4)] _M_char : i8 , #[offset(16)] _M_signed : i128 , #[offset(32)] _M_unsigned : u128 , #[offset(48)] #[byte_size(16)] _M_real : f64 , #[offset(64)] #[byte_size(16)] _M_text : std_basic_string_view_char__std_char_traits_char__ , #[offset(80)] #[byte_size(8)] _M_pointer : AnyPtr , #[offset(88)] #[byte_size(16)] _M_handle : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this = this.const_cast(); let parse = parse.as_pointer(); let context = context.as_pointer(); ;
;
switch! ( match field!(this , _M_kind).read() { __v if __v == std___format___kind_none  => {   { __invalid_arg_id_171 ( ) }   ;
}, __v if __v == std___format___kind_boolean  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6__Bool (   field!(this , _M_unsigned).read() != 0_u128   , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_character  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_char ( field!(this , _M_char).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_integer || __v == std___format___kind_long_integer || __v == std___format___kind_widest_integer  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6___int128 ( field!(this , _M_signed).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_unsigned_integer || __v == std___format___kind_unsigned_long_integer || __v == std___format___kind_unsigned_widest_integer  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_unsigned___int128 ( field!(this , _M_unsigned).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_single  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_float (   field!(this , _M_real).read() as f32   , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_real  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_double ( field!(this , _M_real).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_long_real  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_long_double ( field!(this , _M_real).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_c_string || __v == std___format___kind_string  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_class_std_basic_string_view_char_ ( field!(this , _M_text).cloned() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_pointer  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_const_void_ptr ( field!(this , _M_pointer).cloned() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_handle  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::format ( LvalueRef::bind(field_ptr!(this , _M_handle) ) , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
},  _ => {} } ) ;
} pub fn _S_make_3_long ( value: LvalueRef<i64 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ::std::mem::size_of::<i64>() <= ::std::mem::size_of::<i32>()   { std___format___kind_integer } else { if   ::std::mem::size_of::<i64>() <= ::std::mem::size_of::<i64>()   { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed =   (value.read()) as i128   ;
} } } } } return arg ;
} pub fn _S_make_3_int ( value: LvalueRef<i32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ::std::mem::size_of::<i32>() <= ::std::mem::size_of::<i32>()   { std___format___kind_integer } else { if   ::std::mem::size_of::<i32>() <= ::std::mem::size_of::<i64>()   { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed =   (value.read()) as i128   ;
} } } } } return arg ;
} pub fn _S_make_3_unsigned_int ( value: LvalueRef<u32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ::std::mem::size_of::<u32>() <= ::std::mem::size_of::<i32>()   { std___format___kind_unsigned_integer } else { if   ::std::mem::size_of::<u32>() <= ::std::mem::size_of::<i64>()   { std___format___kind_unsigned_long_integer } else { std___format___kind_unsigned_widest_integer } } ;
arg . _M_unsigned =   (value.read()) as u128   ;
} } } } } return arg ;
} pub fn _S_make_3_const_char_ptr ( value: LvalueRef<Ptr< i8 > >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(),  value.read()  ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} } } } } } } } return arg ;
} pub fn _S_make_3_const_unsigned_int ( value: LvalueRef<Const<u32 >>, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.const_cast(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ::std::mem::size_of::<u32>() <= ::std::mem::size_of::<i32>()   { std___format___kind_unsigned_integer } else { if   ::std::mem::size_of::<u32>() <= ::std::mem::size_of::<i64>()   { std___format___kind_unsigned_long_integer } else { std___format___kind_unsigned_widest_integer } } ;
arg . _M_unsigned =   (value.read()) as u128   ;
} } } } } return arg ;
} pub fn _M_visit_4_class__lambda_at_format_1314_23_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) -> usize { let this = this.const_cast(); let visitor = visitor.as_pointer(); ;
;
'switch: { match { field!(this , _M_kind).read()  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(bool ,) -> usize >(0) .call (   field!(this , _M_unsigned).read() != 0_u128   , ) }   ;
}, __v if __v == std___format___kind_character  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(i8 ,) -> usize >(1) .call ( field!(this , _M_char).read() , ) }   ;
}, __v if __v == std___format___kind_integer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(i32 ,) -> usize >(2) .call (   field!(this , _M_signed).read() as i32   , ) }   ;
}, __v if __v == std___format___kind_unsigned_integer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(u32 ,) -> usize >(3) .call (   field!(this , _M_unsigned).read() as u32   , ) }   ;
}, __v if __v == std___format___kind_long_integer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(i64 ,) -> usize >(4) .call (   field!(this , _M_signed).read() as i64   , ) }   ;
}, __v if __v == std___format___kind_unsigned_long_integer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(u64 ,) -> usize >(5) .call (   field!(this , _M_unsigned).read() as u64   , ) }   ;
}, __v if __v == std___format___kind_widest_integer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(i128 ,) -> usize >(6) .call ( field!(this , _M_signed).read() , ) }   ;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(u128 ,) -> usize >(7) .call ( field!(this , _M_unsigned).read() , ) }   ;
}, __v if __v == std___format___kind_single  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(f32 ,) -> usize >(8) .call (   field!(this , _M_real).read() as f32   , ) }   ;
}, __v if __v == std___format___kind_real  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(f64 ,) -> usize >(9) .call ( field!(this , _M_real).read() , ) }   ;
}, __v if __v == std___format___kind_long_real  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(f64 ,) -> usize >(10) .call ( field!(this , _M_real).read() , ) }   ;
}, __v if __v == std___format___kind_c_string  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(Ptr< i8 > ,) -> usize >(11) .call (   { std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(field_ptr!(this , _M_text) ) , ) }   , ) }   ;
}, __v if __v == std___format___kind_string  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize >(12) .call ( field!(this , _M_text).cloned() , ) }   ;
}, __v if __v == std___format___kind_pointer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(AnyPtr ,) -> usize >(13) .call ( field!(this , _M_pointer).cloned() , ) }   ;
}, __v if __v == std___format___kind_handle  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle ,) -> usize >(14) .call ( field!(this , _M_handle).cloned() , ) }   ;
},  _ => {} } } ;
return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(std_monostate ,) -> usize >(15) .call ( <std_monostate >::default() , ) }   ;
} fn _S_format_6__Bool ( mut value : bool , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_bool__char_ > = Rc::new(RefCell::new(<std_formatter_bool__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___integer_formatter_char___s__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_bool__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_char ( mut value : i8 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_char__char_ > = Rc::new(RefCell::new(<std_formatter_char__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___integer_formatter_char___c__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_char__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6___int128 ( mut value : i128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter___int128__char_ > = Rc::new(RefCell::new(<std_formatter___int128__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_unsigned___int128 ( mut value : u128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_unsigned___int128__char_ > = Rc::new(RefCell::new(<std_formatter_unsigned___int128__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_unsigned___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_float ( mut value : f32 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_float__char_ > = Rc::new(RefCell::new(<std_formatter_float__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___float_formatter_char_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_float__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_double__char_ > = Rc::new(RefCell::new(<std_formatter_double__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___float_formatter_char_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_long_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_long_double__char_ > = Rc::new(RefCell::new(<std_formatter_long_double__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___float_formatter_char_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_long_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_class_std_basic_string_view_char_ ( mut value : std_basic_string_view_char__std_char_traits_char__ , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_std_basic_string_view_char__std_char_traits_char____char_ > = Rc::new(RefCell::new(<std_formatter_std_basic_string_view_char__std_char_traits_char____char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___string_formatter_char_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_std_basic_string_view_char__std_char_traits_char____char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , (value ).clone() , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_const_void_ptr ( mut value : AnyPtr , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_const_void_ptr__char_ > = Rc::new(RefCell::new(<std_formatter_const_void_ptr__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std_formatter_const_void_ptr__char_::parse ( LvalueRef::bind(formatter .as_pointer() ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_const_void_ptr__char_::format_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , (value ).clone() , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind_none , _M_char : 0_i8 , _M_signed : 0_i128 , _M_unsigned : 0_u128 , _M_real : 0_f64 , _M_text : <std_basic_string_view_char__std_char_traits_char__ >::default() , _M_pointer : AnyPtr::default() , _M_handle : <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle >::default() , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_1(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(  2_u64 as usize   ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_2(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(  1_u64 as usize   ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { #[offset(0)] #[byte_size(8)] _M_args : Ptr< std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > , #[offset(8)] _M_size : usize , }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn get ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this = this.const_cast(); return if   i < field!(this , _M_size).read()   { ( *elem!(field!(this , _M_args).cloned() , i ) .upgrade().deref()  ).clone() } else { <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() } ;
} }
impl Default for std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : Ptr::<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__>::null() , _M_size : 0_usize , } } } }
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(32)]
pub struct std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { #[offset(0)] #[byte_size(16)] _M_args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , #[offset(16)] #[byte_size(8)] _M_out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(24)] #[byte_size(8)] _M_locale : Ptr< i8 > , }
impl std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { pub  fn constructor_1(this: Ptr<Self>, mut args: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , mut out: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , mut loc: Ptr< i8 > , ) { field!(this, _M_args).write((args ).clone() ); field!(this, _M_out).write((out ).clone() ); field!(this, _M_locale).write((loc ).clone() ); } pub fn arg ( this: LvalueRef<Const<Self>> , mut id : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this = this.const_cast(); return   { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::get ( LvalueRef::bind(field_ptr!(this , _M_args) ) , id , ) }   ;
} pub fn out ( this: LvalueRef<Self> , ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = this.as_pointer(); return ((*this .upgrade().deref()) . _M_out ).clone() ;
} pub fn advance_to ( this: LvalueRef<Self> , mut it : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = this.as_pointer(); field!(this , _M_out) .write( (it ).clone() ) ;
} }
pub fn __unmatched_left_brace_172() {
    {
        __throw_format_error_166(Ptr::<i8>::from_string_literal(
            b"format error: unmatched \'{\' in format string",
        ))
    };
}
pub fn __invalid_arg_id_171() {
    {
        __throw_format_error_166(Ptr::<i8>::from_string_literal(
            b"format error: invalid arg-id in format string",
        ))
    };
}
pub fn __invalid_spec_173() {
    {
        __throw_format_error_166(Ptr::<i8>::from_string_literal(
            b"format error: failed to parse format-spec",
        ))
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std___format___code_point {
    #[offset(0)]
    pub value: u32,
    #[offset(4)]
    pub size: i32,
}
pub fn __decode_174(
    text: std_basic_string_view_char__std_char_traits_char__,
    mut i: usize,
) -> std___format___code_point {
    let text: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(text));
    let unit: Value<FnPtr<fn(usize) -> u32>> = Rc::new(RefCell::new(lambda!(
        {
            let text: Ptr<std_basic_string_view_char__std_char_traits_char__> = text.as_pointer();
        },
        |mut j: usize| -> u32 {
            return if j
                < ({
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        (text).clone(),
                    ))
                }) {
                ((({
                    std_basic_string_view_char__std_char_traits_char__::operator_index(
                        LvalueRef::bind((text).clone()),
                        j,
                    )
                })
                .const_cast()
                .read()) as u8) as u32
            } else {
                0_u32
            };
        }
    )));
    let mut first: u32 = { (*unit.borrow()).call(i) };
    {
        let mut size: i32 = if first < 194_u32 {
            1
        } else {
            if first < 224_u32 {
                2
            } else {
                if first < 240_u32 {
                    3
                } else {
                    if first < 245_u32 { 4 } else { 1 }
                }
            }
        };
        if size == 1 {
            return std___format___code_point {
                value: if first < 128_u32 { first } else { 65533_u32 },
                size: 1,
            };
        }
        let mut value: u32 = first & ((127 >> size) as u32);
        {
            let mut j: i32 = 1;
            'loop_: while j < size {
                'for_body: {
                    let mut next: u32 = { (*unit.borrow()).call((i).wrapping_add(j as usize)) };
                    if (next & 192_u32) != 128_u32 {
                        return std___format___code_point {
                            value: 65533_u32,
                            size: j,
                        };
                    }
                    value = (value << 6) | (next & 63_u32);
                }
                j.prefix_inc();
            }
        }
        let mut valid: bool = (size == 2)
            || ((size == 3) && (value >= 2048_u32) && ((value < 55296_u32) || (value > 57343_u32)))
            || ((size == 4) && (value >= 65536_u32) && (value <= 1114111_u32));
        return std___format___code_point {
            value: if valid { value } else { 65533_u32 },
            size: size,
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __append_175(out: LvalueRef<Vec<i8>>, mut c: u32) {
    let out = out.as_pointer();
    if (c < 128_u32) || (::std::mem::size_of::<i8>() != 1_usize) {
        {
            let mut __tmp_130 = { c as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_130);
                (*__b0).push(0)
            })
        };
    } else if c < 2048_u32 {
        {
            let mut __tmp_131 = { (192_u32 | (c >> 6)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_131);
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_132 = { (128_u32 | (c & 63_u32)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_132);
                (*__b0).push(0)
            })
        };
    } else if c < 65536_u32 {
        {
            let mut __tmp_133 = { (224_u32 | (c >> 12)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_133);
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_134 = { (128_u32 | ((c >> 6) & 63_u32)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_134);
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_135 = { (128_u32 | (c & 63_u32)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_135);
                (*__b0).push(0)
            })
        };
    } else {
        {
            let mut __tmp_136 = { (240_u32 | (c >> 18)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_136);
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_137 = { (128_u32 | ((c >> 12) & 63_u32)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_137);
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_138 = { (128_u32 | ((c >> 6) & 63_u32)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_138);
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_139 = { (128_u32 | (c & 63_u32)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_139);
                (*__b0).push(0)
            })
        };
    }
}
pub fn __is_wide_176(mut c: u32) -> bool {
    return (c >= 4352_u32)
        && ((c <= 4447_u32)
            || ((c >= 8986_u32) && (c <= 8987_u32))
            || (c == 9001_u32)
            || (c == 9002_u32)
            || ((c >= 9193_u32) && (c <= 9196_u32))
            || (c == 9200_u32)
            || (c == 9203_u32)
            || ((c >= 9725_u32) && (c <= 9726_u32))
            || ((c >= 9748_u32) && (c <= 9749_u32))
            || ((c >= 9800_u32) && (c <= 9811_u32))
            || (c == 9855_u32)
            || (c == 9875_u32)
            || (c == 9889_u32)
            || ((c >= 9898_u32) && (c <= 9899_u32))
            || ((c >= 9917_u32) && (c <= 9918_u32))
            || ((c >= 9924_u32) && (c <= 9925_u32))
            || (c == 9934_u32)
            || (c == 9940_u32)
            || (c == 9962_u32)
            || ((c >= 9970_u32) && (c <= 9971_u32))
            || (c == 9973_u32)
            || (c == 9978_u32)
            || (c == 9981_u32)
            || (c == 9989_u32)
            || ((c >= 9994_u32) && (c <= 9995_u32))
            || (c == 10024_u32)
            || (c == 10060_u32)
            || (c == 10062_u32)
            || ((c >= 10067_u32) && (c <= 10069_u32))
            || (c == 10071_u32)
            || ((c >= 10133_u32) && (c <= 10135_u32))
            || (c == 10160_u32)
            || (c == 10175_u32)
            || ((c >= 11035_u32) && (c <= 11036_u32))
            || (c == 11088_u32)
            || (c == 11093_u32)
            || ((c >= 11904_u32) && (c <= 12350_u32))
            || ((c >= 12353_u32) && (c <= 19903_u32))
            || ((c >= 19968_u32) && (c <= 42191_u32))
            || ((c >= 43360_u32) && (c <= 43391_u32))
            || ((c >= 44032_u32) && (c <= 55203_u32))
            || ((c >= 63744_u32) && (c <= 64255_u32))
            || ((c >= 65040_u32) && (c <= 65049_u32))
            || ((c >= 65072_u32) && (c <= 65135_u32))
            || ((c >= 65280_u32) && (c <= 65376_u32))
            || ((c >= 65504_u32) && (c <= 65510_u32))
            || ((c >= 94176_u32) && (c <= 101631_u32))
            || ((c >= 110576_u32) && (c <= 111359_u32))
            || (c == 126980_u32)
            || (c == 127183_u32)
            || (c == 127374_u32)
            || ((c >= 127377_u32) && (c <= 127386_u32))
            || ((c >= 127488_u32) && (c <= 127776_u32))
            || ((c >= 127789_u32) && (c <= 127797_u32))
            || ((c >= 127799_u32) && (c <= 127868_u32))
            || ((c >= 127870_u32) && (c <= 127891_u32))
            || ((c >= 127904_u32) && (c <= 127946_u32))
            || ((c >= 127951_u32) && (c <= 127955_u32))
            || ((c >= 127968_u32) && (c <= 127984_u32))
            || (c == 127988_u32)
            || ((c >= 127992_u32) && (c <= 128062_u32))
            || (c == 128064_u32)
            || ((c >= 128066_u32) && (c <= 128252_u32))
            || ((c >= 128255_u32) && (c <= 128317_u32))
            || ((c >= 128331_u32) && (c <= 128334_u32))
            || ((c >= 128336_u32) && (c <= 128359_u32))
            || (c == 128378_u32)
            || ((c >= 128405_u32) && (c <= 128406_u32))
            || (c == 128420_u32)
            || ((c >= 128507_u32) && (c <= 128591_u32))
            || ((c >= 128640_u32) && (c <= 128709_u32))
            || (c == 128716_u32)
            || ((c >= 128720_u32) && (c <= 128722_u32))
            || ((c >= 128725_u32) && (c <= 128727_u32))
            || ((c >= 128732_u32) && (c <= 128735_u32))
            || ((c >= 128747_u32) && (c <= 128748_u32))
            || ((c >= 128756_u32) && (c <= 128764_u32))
            || ((c >= 128992_u32) && (c <= 129003_u32))
            || (c == 129008_u32)
            || ((c >= 129292_u32) && (c <= 129338_u32))
            || ((c >= 129340_u32) && (c <= 129349_u32))
            || ((c >= 129351_u32) && (c <= 129535_u32))
            || ((c >= 129648_u32) && (c <= 129791_u32))
            || ((c >= 131072_u32) && (c <= 196605_u32))
            || ((c >= 196608_u32) && (c <= 262141_u32)));
}
pub fn __extends_grapheme_177(mut c: u32) -> bool {
    return (c >= 768_u32)
        && ((c <= 879_u32)
            || ((c >= 1155_u32) && (c <= 1161_u32))
            || ((c >= 1425_u32) && (c <= 1469_u32))
            || (c == 1471_u32)
            || (c == 1473_u32)
            || (c == 1474_u32)
            || (c == 1476_u32)
            || (c == 1477_u32)
            || (c == 1479_u32)
            || ((c >= 1552_u32) && (c <= 1562_u32))
            || ((c >= 1611_u32) && (c <= 1631_u32))
            || (c == 1648_u32)
            || ((c >= 1750_u32) && (c <= 1756_u32))
            || ((c >= 1759_u32) && (c <= 1764_u32))
            || ((c >= 2304_u32) && (c <= 2307_u32))
            || ((c >= 2362_u32) && (c <= 2364_u32))
            || ((c >= 2366_u32) && (c <= 2383_u32))
            || (c == 3633_u32)
            || ((c >= 3636_u32) && (c <= 3642_u32))
            || ((c >= 3655_u32) && (c <= 3662_u32))
            || ((c >= 4448_u32) && (c <= 4607_u32))
            || ((c >= 6832_u32) && (c <= 6862_u32))
            || ((c >= 7616_u32) && (c <= 7679_u32))
            || (c == 8204_u32)
            || (c == 8205_u32)
            || ((c >= 8400_u32) && (c <= 8432_u32))
            || ((c >= 12330_u32) && (c <= 12335_u32))
            || (c == 12441_u32)
            || (c == 12442_u32)
            || ((c >= 65024_u32) && (c <= 65039_u32))
            || ((c >= 65056_u32) && (c <= 65071_u32))
            || ((c >= 127995_u32) && (c <= 127999_u32))
            || ((c >= 917536_u32) && (c <= 917631_u32))
            || ((c >= 917760_u32) && (c <= 917999_u32)));
}
pub fn __truncate_178(
    text: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    mut limit: usize,
) -> usize {
    let text = text.as_pointer();
    let mut width: usize = 0_usize;
    let mut i: usize = 0_usize;
    let mut joined: bool = false;
    let mut flag: bool = false;
    'loop_: while { i } < {
        {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                (text).clone(),
            ))
        }
    } {
        let mut c: std___format___code_point = { __decode_174(text.read(), i) };
        let mut region: bool = (c.value >= 127462_u32) && (c.value <= 127487_u32);
        if (i == 0_usize)
            || (!(({ __extends_grapheme_177(c.value) }) || (joined) || ((region) && (flag))))
        {
            let mut added: usize = if { __is_wide_176(c.value) } { 2 } else { 1 } as usize;
            if added > (limit).wrapping_sub(width) {
                let __rhs = {
                    std_basic_string_view_char__std_char_traits_char__::substr(
                        LvalueRef::bind((text).clone()),
                        0_usize,
                        i,
                    )
                };
                text.write(__rhs);
                break;
            }
            width = { (width).wrapping_add(added) };
            flag = region;
        } else {
            flag = false;
        }
        joined = c.value == 8205_u32;
        i = { (i).wrapping_add(c.size as usize) };
    }
    return width;
}
pub fn __pad_179(out: LvalueRef<Vec<i8>>, mut n: usize, mut fill: u32) {
    let out = out.as_pointer();
    'loop_: while n != 0_usize {
        'for_body: {
            {
                __append_175(LvalueRef::bind((out).clone()), fill)
            };
        }
        n.prefix_dec();
    }
}
pub fn __int_from_arg_180(
    arg: LvalueRef<Const<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >>,
) -> usize {
    let arg = arg.const_cast();
    return {
        temporary!(__tmp_140: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = (arg).clone();
            temporary!(__tmp_140 = Rc::new(RefCell::new(lambda! ( Generic , { } , | mut value : bool , | -> usize { ;
;
{ { } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i8 , | -> usize { ;
;
{ { } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { if   value >= 0   { return   value as usize   ;
} } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u32 , | -> usize { ;
;
{ { if   value >= 0_u32   { return   value as usize   ;
} } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i64 , | -> usize { ;
;
{ { if   value >= 0_i64   { return   value as usize   ;
} } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u64 , | -> usize { ;
;
{ { if   value >= 0_u64   { return   value as usize   ;
} } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i128 , | -> usize { ;
;
{ { } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u128 , | -> usize { ;
;
{ { } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f32 , | -> usize { ;
;
{ { } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : Ptr< i8 > , | -> usize { ;
;
{ { } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_string_view_char__std_char_traits_char__ , | -> usize { ;
;
{ { } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : AnyPtr , | -> usize { ;
;
{ { } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , | -> usize { ;
;
{ { } } ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_monostate , | -> usize { ;
;
{   { __invalid_arg_id_171 ( ) }   ;
} ( { __throw_format_error_166 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } ) )));
            std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_visit_4_class__lambda_at_format_1314_23_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_140.as_pointer() ) , )
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___spec {
    #[offset(0)]
    pub fill: u32,
    #[offset(4)]
    pub align: i8,
    #[offset(5)]
    pub sign: i8,
    #[offset(6)]
    pub alternate: bool,
    #[offset(7)]
    pub zero: bool,
    #[offset(8)]
    pub localized: bool,
    #[offset(9)]
    pub width_is_arg: bool,
    #[offset(10)]
    pub has_width: bool,
    #[offset(11)]
    pub precision_is_arg: bool,
    #[offset(12)]
    pub has_precision: bool,
    #[offset(16)]
    pub width: usize,
    #[offset(24)]
    pub precision: usize,
    #[offset(32)]
    pub type_: i8,
}
impl std___format___spec {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            temporary!(__tmp_141: Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if field!(this, width_is_arg).read() {
                {
                    temporary!(
                        __tmp_141 = Rc::new(RefCell::new({
                            std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind((context ).clone()) , field!(this , width).read() , )
                        }))
                    );
                    __int_from_arg_180(LvalueRef::bind(__tmp_141.as_pointer()))
                }
            } else {
                field!(this, width).read()
            }
        };
    }
    pub fn _M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            temporary!(__tmp_142: Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if field!(this, precision_is_arg).read() {
                {
                    temporary!(
                        __tmp_142 = Rc::new(RefCell::new({
                            std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind((context ).clone()) , field!(this , precision).read() , )
                        }))
                    );
                    __int_from_arg_180(LvalueRef::bind(__tmp_142.as_pointer()))
                }
            } else {
                field!(this, precision).read()
            }
        };
    }
}
impl Default for std___format___spec {
    fn default() -> Self {
        {
            std___format___spec {
                fill: ((' ' as i8) as u32),
                align: 0_i8,
                sign: 0_i8,
                alternate: false,
                zero: false,
                localized: false,
                width_is_arg: false,
                has_width: false,
                precision_is_arg: false,
                has_precision: false,
                width: 0_usize,
                precision: 0_usize,
                type_: 0_i8,
            }
        }
    }
}
pub fn __is_digit_181(mut c: i8) -> bool {
    return ((c as i32) >= (('0' as i8) as i32)) && ((c as i32) <= (('9' as i8) as i32));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(64)]
pub struct std___format___spec_parser_char_ {
    #[offset(0)]
    #[byte_size(8)]
    pub context: Ptr<std_basic_format_parse_context_char_>,
    #[offset(8)]
    #[byte_size(8)]
    pub first: Ptr<i8>,
    #[offset(16)]
    #[byte_size(8)]
    pub last: Ptr<i8>,
    #[offset(24)]
    #[byte_size(40)]
    pub spec: std___format___spec,
}
impl std___format___spec_parser_char_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) {
        let context = context.as_pointer();
        field!(this, context).write((context).clone());
        field!(this, first).write({
            std_basic_format_parse_context_char_::begin(LvalueRef::bind((context).clone()))
        });
        field!(this, last).write({
            std_basic_format_parse_context_char_::end(LvalueRef::bind((context).clone()))
        });
        field!(this, spec).write(<std___format___spec>::default());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ field!(this, first).cloned() } == { field!(this, last).cloned() })
            || (((field!(this, first).cloned().read()) as i32) == (('}' as i8) as i32));
    }
    pub fn to_align(mut c: i8) -> i8 {
        return if ((c as i32) == (('<' as i8) as i32))
            || ((c as i32) == (('>' as i8) as i32))
            || ((c as i32) == (('^' as i8) as i32))
        {
            c as i8
        } else {
            '\0' as i8
        };
    }
    pub fn fill_and_align(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) })
            || (((field!(this, first).cloned().read()) as i32) == (('{' as i8) as i32))
        {
            return;
        }
        object!(
            text,
            std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                field!(this, first).cloned(),
                field!(this, last).cloned()
            )
        );
        let mut c: std___format___code_point =
            { __decode_174({ (*text.borrow()).clone() }, 0_usize) };
        let mut size: usize = c.size as usize;
        if (size
            < ({
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    text.as_pointer(),
                ))
            }))
            && (({
                std___format___spec_parser_char_::to_align(
                    ({
                        std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(text.as_pointer()),
                            size,
                        )
                    })
                    .const_cast()
                    .read(),
                )
            }) != 0)
        {
            field!(field!(this, spec), fill).write(c.value);
            let __rhs = {
                std___format___spec_parser_char_::to_align(
                    ({
                        std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(text.as_pointer()),
                            size,
                        )
                    })
                    .const_cast()
                    .read(),
                )
            };
            field!(field!(this, spec), align).write(__rhs);
            {
                let _ptr = field!(this, first);
                _ptr.write(_ptr.read() + (size).wrapping_add(1_usize))
            };
        } else if ({
            std___format___spec_parser_char_::to_align(field!(this, first).cloned().read())
        }) != 0
        {
            let __rhs =
                { std___format___spec_parser_char_::to_align(field!(this, first).cloned().read()) };
            field!(field!(this, spec), align).write(__rhs);
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    pub fn sign(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (!({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) }))
            && ((((field!(this, first).cloned().read()) as i32) == (('+' as i8) as i32))
                || (((field!(this, first).cloned().read()) as i32) == (('-' as i8) as i32))
                || (((field!(this, first).cloned().read()) as i32) == ((' ' as i8) as i32)))
        {
            field!(field!(this, spec), sign).write((field!(this, first).cloned().read()) as i8);
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    pub fn flag(this: LvalueRef<Self>, mut c: i8) -> bool {
        let this = this.as_pointer();
        if ({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) })
            || ({ (field!(this, first).cloned().read()) as i32 } != { c as i32 })
        {
            return false;
        }
        field!(this, first).with_mut(|__v| {
            __v.prefix_inc();
        });
        return true;
    }
    pub fn integer(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        let mut value: usize = 0_usize;
        'loop_: while ({ field!(this, first).cloned() } != { field!(this, last).cloned() })
            && ({ __is_digit_181(field!(this, first).cloned().read()) })
        {
            'for_body: {
                value = ((value).wrapping_mul(10_usize)).wrapping_add(
                    (((field!(this, first).cloned().read()) as i32) - (('0' as i8) as i32))
                        as usize,
                );
                if value > 65535_usize {
                    {
                        __throw_format_error_166(Ptr::<i8>::from_string_literal(
                            b"format error: invalid width or precision in format-spec",
                        ))
                    };
                }
            }
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
        return value;
    }
    pub fn width_or_precision(
        this: LvalueRef<Self>,
        value: LvalueRef<usize>,
        is_arg: LvalueRef<bool>,
    ) -> bool {
        let this = this.as_pointer();
        let value = value.as_pointer();
        let is_arg = is_arg.as_pointer();
        if { field!(this, first).cloned() } == { field!(this, last).cloned() } {
            return false;
        }
        if { __is_digit_181(field!(this, first).cloned().read()) } {
            let __rhs =
                { std___format___spec_parser_char_::integer(LvalueRef::bind(this.clone())) };
            value.write(__rhs);
            return true;
        }
        if ((field!(this, first).cloned().read()) as i32) != (('{' as i8) as i32) {
            return false;
        }
        is_arg.write(true);
        field!(this, first).with_mut(|__v| {
            __v.prefix_inc();
        });
        if { field!(this, first).cloned() } == { field!(this, last).cloned() } {
            {
                __unmatched_left_brace_172()
            };
        }
        if ((field!(this, first).cloned().read()) as i32) == (('}' as i8) as i32) {
            let __rhs = {
                std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(
                    (field!(this, context).cloned()).clone(),
                ))
            };
            value.write(__rhs);
        } else {
            let __rhs = { std___format___spec_parser_char_::arg_id(LvalueRef::bind(this.clone())) };
            value.write(__rhs);
            if ({ field!(this, first).cloned() } == { field!(this, last).cloned() })
                || (((field!(this, first).cloned().read()) as i32) != (('}' as i8) as i32))
            {
                {
                    __invalid_arg_id_171()
                };
            }
        }
        field!(this, first).with_mut(|__v| {
            __v.prefix_inc();
        });
        return true;
    }
    pub fn arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        let mut id: usize = 0_usize;
        if ({ field!(this, first).cloned() } == { field!(this, last).cloned() })
            || (!({ __is_digit_181(field!(this, first).cloned().read()) }))
        {
            {
                __invalid_arg_id_171()
            };
        }
        if ((field!(this, first).cloned().read()) as i32) == (('0' as i8) as i32) {
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        } else {
            'loop_: while ({ field!(this, first).cloned() } != { field!(this, last).cloned() })
                && ({ __is_digit_181(field!(this, first).cloned().read()) })
            {
                'for_body: {
                    id = ((id).wrapping_mul(10_usize)).wrapping_add(
                        (((field!(this, first).cloned().read()) as i32) - (('0' as i8) as i32))
                            as usize,
                    );
                    if id > 65535_usize {
                        {
                            __invalid_arg_id_171()
                        };
                    }
                }
                field!(this, first).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
        }
        ({
            std_basic_format_parse_context_char_::check_arg_id(
                LvalueRef::bind((field!(this, context).cloned()).clone()),
                id,
            )
        });
        return id;
    }
    pub fn width(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if { std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) } {
            return;
        }
        if ((field!(this, first).cloned().read()) as i32) == (('0' as i8) as i32) {
            {
                __throw_format_error_166(Ptr::<i8>::from_string_literal(
                    b"format error: width must be non-zero in format string",
                ))
            };
        }
        let __rhs = {
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), width)),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), width_is_arg)),
            )
        };
        field!(field!(this, spec), has_width).write(__rhs);
    }
    pub fn precision(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !({ std___format___spec_parser_char_::flag(LvalueRef::bind(this.clone()), '.' as i8) }) {
            return;
        }
        if !({
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), precision)),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), precision_is_arg)),
            )
        }) {
            {
                __throw_format_error_166(Ptr::<i8>::from_string_literal(
                    b"format error: missing precision after \'.\' in format string",
                ))
            };
        }
        field!(field!(this, spec), has_precision).write(true);
    }
    pub fn type_(this: LvalueRef<Self>, mut types: Ptr<i8>) {
        let this = this.as_pointer();
        if { std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) } {
            return;
        }
        'loop_: while ((types.read()) as i32) != (('\0' as i8) as i32) {
            'for_body: {
                if { (field!(this, first).cloned().read()) as i32 } == { (types.read()) as i32 } {
                    field!(field!(this, spec), type_).write(types.read());
                    field!(this, first).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    break 'loop_;
                }
            }
            types.prefix_inc();
        }
        if !({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) }) {
            {
                __invalid_spec_173()
            };
        }
    }
}
pub fn __write_padded_182(
    text: std_basic_string_view_char__std_char_traits_char__,
    mut text_width: usize,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
    mut align: i8,
    mut fill: u32,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context = context.as_pointer();
    let spec = spec.const_cast();
    let text: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(text));
    let mut width: usize = {
        std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind((spec ).clone()) , LvalueRef ::bind ( (context ).clone() ) , )
    };
    let out : Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind((context ).clone()) , ) }   )) ;
    if width <= text_width {
        {
            let __begin0: Value<Ptr<i8>> = Rc::new(RefCell::new({
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    text.as_pointer(),
                ))
            }));
            let __end0: Value<Ptr<i8>> = Rc::new(RefCell::new({
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    text.as_pointer(),
                ))
            }));
            'loop_: for _ in Iterator::new(
                (__begin0.as_pointer()).bind_lvalue(),
                (__end0.as_pointer()).bind_lvalue_const(),
            ) {
                let c: Value<i8> = Rc::new(RefCell::new((*__begin0.borrow()).read()));
                {
                    temporary!(__tmp_143: Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_143 = Rc::new(RefCell::new(  { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(out .as_pointer() ) , 0 , ) }   )))) , ) }   ).as_pointer() ) , LvalueRef ::bind ( c .as_pointer() ) , )
                };
            }
        }
        return (*out.borrow()).clone();
    }
    let mut padding: usize = (width).wrapping_sub(text_width);
    let mut before: usize = if (align as i32) == (('>' as i8) as i32) {
        padding
    } else {
        if (align as i32) == (('^' as i8) as i32) {
            (padding).wrapping_div(2_usize)
        } else {
            0_usize
        }
    };
    let padded: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_padded = DestroyGuard::new(&padded);
    {
        __pad_179(LvalueRef::bind(padded.as_pointer()), before, fill)
    };
    {
        basic_string_append_183(
            LvalueRef::bind(padded.as_pointer()),
            LvalueRef::bind(text.as_pointer()),
        )
    };
    {
        __pad_179(
            LvalueRef::bind(padded.as_pointer()),
            (padding).wrapping_sub(before),
            fill,
        )
    };
    {
        let __begin0: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec(padded.decay())));
        let __end0: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((padded.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let c: Value<i8> = Rc::new(RefCell::new(
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read(),
            ));
            {
                temporary!(__tmp_144: Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_144 = Rc::new(RefCell::new(  { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(out .as_pointer() ) , 0 , ) }   )))) , ) }   ).as_pointer() ) , LvalueRef ::bind ( c .as_pointer() ) , )
            };
        }
    }
    return (*out.borrow()).clone();
}
pub fn __write_number_170(
    number: std_basic_string_view_char__std_char_traits_char__,
    mut prefix: usize,
    mut pads_with_zeros: bool,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context = context.as_pointer();
    let spec = spec.const_cast();
    let number: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(number));
    object!(text, Vec<i8>, |text| {
        temporary!(__tmp_145: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_145 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_167(
                text.clone(),
                {
                    std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                        number.as_pointer(),
                    ))
                },
                {
                    std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                        number.as_pointer(),
                    ))
                },
                LvalueRef::bind(__tmp_145.as_pointer()),
            )
        }
    });
    if (!(field!(spec, align).read() != 0)) && (field!(spec, zero).read()) && (pads_with_zeros) {
        let mut width: usize = {
            std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind((spec ).clone()) , LvalueRef ::bind ( (context ).clone() ) , )
        };
        if width > ((*text.borrow()).len() - 1) {
            {
                basic_string_insert_184(
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    { (width).wrapping_sub((*text.borrow()).len() - 1) },
                    ('0' as i8) as i8,
                )
            };
        }
    }
    return {
        __write_padded_182(
            { basic_string_convert_168(LvalueRef::bind(text.as_pointer())) },
            { (*text.borrow()).len() - 1 },
            LvalueRef::bind((context).clone()),
            LvalueRef::bind((spec).clone()),
            if field!(spec, align).read() != 0 {
                field!(spec, align).read()
            } else {
                '>' as i8
            },
            if field!(spec, align).read() != 0 {
                field!(spec, fill).read()
            } else {
                32 as u32
            },
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___string_formatter_char_ {
    #[offset(0)]
    #[byte_size(40)]
    _M_spec: std___format___spec,
}
impl std___format___string_formatter_char_ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        {
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::precision(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                Ptr::<i8>::from_string_literal(b"s"),
            )
        };
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            std___format___string_formatter_char_::_M_format_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , text , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
    fn _M_format_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        let mut width: usize = 0_usize;
        if (field!(field!(this, _M_spec), has_width).read())
            || (field!(field!(this, _M_spec), has_precision).read())
        {
            width = {
                __truncate_178(
                    LvalueRef::bind(text.as_pointer()),
                    if field!(field!(this, _M_spec), has_precision).read() {
                        {
                            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
                        }
                    } else {
                        -1_i32 as usize
                    },
                )
            };
        }
        return {
            __write_padded_182(
                { (*text.borrow()).clone() },
                width,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if field!(field!(this, _M_spec), align).read() != 0 {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    '<' as i8
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        };
    }
}
impl Default for std___format___string_formatter_char_ {
    fn default() -> Self {
        {
            std___format___string_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub fn __write_digits_169(
    mut end: Ptr<i8>,
    mut value: u128,
    mut base: u32,
    upper: bool,
) -> Ptr<i8> {
    let upper: Value<bool> = Rc::new(RefCell::new(upper));
    let digit: Value<FnPtr<fn(u32) -> i8>> = Rc::new(RefCell::new(lambda!(
        {
            let upper: Ptr<bool> = upper.as_pointer();
        },
        |mut n: u32| -> i8 {
            return if n < 10_u32 {
                (('0' as i8) as u32).wrapping_add(n)
            } else {
                (((if upper.read() { 'A' as i8 } else { 'a' as i8 }) as u32).wrapping_add(n))
                    .wrapping_sub(10_u32)
            } as i8;
        }
    )));
    'loop_: while value > ((<u64>::MAX) as u128) {
        let __rhs = { (*digit.borrow()).call(((value).wrapping_rem(base as u128)) as u32) };
        (*end.prefix_dec()).write(__rhs);
        value = { (value).wrapping_div(base as u128) };
    }
    let mut rest: u64 = value as u64;
    let mut __do_while = true;
    'loop_: while __do_while || (rest != 0_u64) {
        __do_while = false;
        let __rhs = { (*digit.borrow()).call(((rest).wrapping_rem(base as u64)) as u32) };
        (*end.prefix_dec()).write(__rhs);
        rest = { (rest).wrapping_div(base as u64) };
    }
    return end;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___integer_formatter_char___s__ {
    #[offset(0)]
    #[byte_size(40)]
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___s__ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        {
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::sign(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '#' as i8)
        };
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '0' as i8)
        };
        (*parser.borrow_mut()).spec.zero = __rhs;
        {
            std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), 'L' as i8)
        };
        (*parser.borrow_mut()).spec.localized = __rhs;
        {
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                if (('s' as i8) as i32) == (('s' as i8) as i32) {
                    Ptr::<i8>::from_string_literal(b"bBdoxXs")
                } else {
                    Ptr::<i8>::from_string_literal(b"bBcdoxX")
                },
            )
        };
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        if (field!(field!(this, _M_spec), type_).read() as i32) == 0 {
            field!(field!(this, _M_spec), type_).write('s' as i8);
        }
        if ((('s' as i8) as i32) != (('d' as i8) as i32))
            && (((field!(field!(this, _M_spec), type_).read() as i32) == (('s' as i8) as i32))
                || ((field!(field!(this, _M_spec), type_).read() as i32) == (('?' as i8) as i32)))
            && ((field!(field!(this, _M_spec), sign).read() != 0)
                || (field!(field!(this, _M_spec), alternate).read())
                || (field!(field!(this, _M_spec), zero).read()))
        {
            {
                __throw_format_error_166(if (('s' as i8) as i32) == (('s' as i8) as i32) {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'bool\'" )
                } else {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'charT\'" )
                })
            };
        }
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        return {
            __write_padded_182(
                { (*text.borrow()).clone() },
                {
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                },
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if field!(field!(this, _M_spec), align).read() != 0 {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    '<' as i8
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        };
    }
    pub fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        c: i8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        return {
            std___format___integer_formatter_char___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(),   c .as_pointer()   , 1_usize ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
    pub fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut type_: i8 = field!(field!(this, _M_spec), type_).read();
        if (type_ as i32) == (('c' as i8) as i32) {
            let mut limit: u128 = (<i8>::MAX) as u128;
            if if negative {
                (!(true)) || (value > (limit).wrapping_add(1_u128))
            } else {
                value > limit
            } {
                {
                    __throw_format_error_166(Ptr::<i8>::from_string_literal(
                        b"format error: integer not representable as character",
                    ))
                };
            }
            let mut c: i8 = value as i8;
            return {
                std___format___integer_formatter_char___s__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , if negative {   - ( c as i32 ) as i8   } else { c } , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..131).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as i8) as i32))
            || ((type_ as i32) == (('B' as i8) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as i8) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as i8) as i32))
                    || ((type_ as i32) == (('X' as i8) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: Ptr<i8> = {
            __write_digits_169(
                (end).clone(),
                value,
                base,
                (type_ as i32) == (('X' as i8) as i32),
            )
        };
        let mut begin: Ptr<i8> = (digits).clone();
        if (field!(field!(this, _M_spec), alternate).read())
            && (base != 10_u32)
            && (!((base == 8_u32) && (value == 0_u128)))
        {
            if base != 8_u32 {
                (*begin.prefix_dec()).write(type_);
            }
            (*begin.prefix_dec()).write('0' as i8);
        }
        if negative {
            (*begin.prefix_dec()).write('-' as i8);
        } else if ((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
            || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32))
        {
            (*begin.prefix_dec()).write(field!(field!(this, _M_spec), sign).read());
        }
        return {
            __write_number_170(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        (((end).clone() - (begin).clone()) as i64) as usize,
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                ((digits - (begin).clone()) as i64) as usize,
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
    pub fn _M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = value < 0_u32;
        return {
            std___format___integer_formatter_char___s__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___s__ {
    fn default() -> Self {
        {
            std___format___integer_formatter_char___s__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___integer_formatter_char___c__ {
    #[offset(0)]
    #[byte_size(40)]
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___c__ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        {
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::sign(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '#' as i8)
        };
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '0' as i8)
        };
        (*parser.borrow_mut()).spec.zero = __rhs;
        {
            std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), 'L' as i8)
        };
        (*parser.borrow_mut()).spec.localized = __rhs;
        {
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                if (('c' as i8) as i32) == (('s' as i8) as i32) {
                    Ptr::<i8>::from_string_literal(b"bBdoxXs")
                } else {
                    Ptr::<i8>::from_string_literal(b"bBcdoxX")
                },
            )
        };
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        if (field!(field!(this, _M_spec), type_).read() as i32) == 0 {
            field!(field!(this, _M_spec), type_).write('c' as i8);
        }
        if ((('c' as i8) as i32) != (('d' as i8) as i32))
            && (((field!(field!(this, _M_spec), type_).read() as i32) == (('c' as i8) as i32))
                || ((field!(field!(this, _M_spec), type_).read() as i32) == (('?' as i8) as i32)))
            && ((field!(field!(this, _M_spec), sign).read() != 0)
                || (field!(field!(this, _M_spec), alternate).read())
                || (field!(field!(this, _M_spec), zero).read()))
        {
            {
                __throw_format_error_166(if (('c' as i8) as i32) == (('s' as i8) as i32) {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'bool\'" )
                } else {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'charT\'" )
                })
            };
        }
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        return {
            __write_padded_182(
                { (*text.borrow()).clone() },
                {
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                },
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if field!(field!(this, _M_spec), align).read() != 0 {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    '<' as i8
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        };
    }
    pub fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        c: i8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        return {
            std___format___integer_formatter_char___c__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(),   c .as_pointer()   , 1_usize ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
    pub fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut type_: i8 = field!(field!(this, _M_spec), type_).read();
        if (type_ as i32) == (('c' as i8) as i32) {
            let mut limit: u128 = (<i8>::MAX) as u128;
            if if negative {
                (!(true)) || (value > (limit).wrapping_add(1_u128))
            } else {
                value > limit
            } {
                {
                    __throw_format_error_166(Ptr::<i8>::from_string_literal(
                        b"format error: integer not representable as character",
                    ))
                };
            }
            let mut c: i8 = value as i8;
            return {
                std___format___integer_formatter_char___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , if negative {   - ( c as i32 ) as i8   } else { c } , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..131).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as i8) as i32))
            || ((type_ as i32) == (('B' as i8) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as i8) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as i8) as i32))
                    || ((type_ as i32) == (('X' as i8) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: Ptr<i8> = {
            __write_digits_169(
                (end).clone(),
                value,
                base,
                (type_ as i32) == (('X' as i8) as i32),
            )
        };
        let mut begin: Ptr<i8> = (digits).clone();
        if (field!(field!(this, _M_spec), alternate).read())
            && (base != 10_u32)
            && (!((base == 8_u32) && (value == 0_u128)))
        {
            if base != 8_u32 {
                (*begin.prefix_dec()).write(type_);
            }
            (*begin.prefix_dec()).write('0' as i8);
        }
        if negative {
            (*begin.prefix_dec()).write('-' as i8);
        } else if ((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
            || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32))
        {
            (*begin.prefix_dec()).write(field!(field!(this, _M_spec), sign).read());
        }
        return {
            __write_number_170(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        (((end).clone() - (begin).clone()) as i64) as usize,
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                ((digits - (begin).clone()) as i64) as usize,
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
    pub fn _M_format_value_5_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value as i32) < 0;
        return {
            std___format___integer_formatter_char___c__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___c__ {
    fn default() -> Self {
        {
            std___format___integer_formatter_char___c__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___integer_formatter_char___d__ {
    #[offset(0)]
    #[byte_size(40)]
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___d__ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        {
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::sign(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '#' as i8)
        };
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '0' as i8)
        };
        (*parser.borrow_mut()).spec.zero = __rhs;
        {
            std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), 'L' as i8)
        };
        (*parser.borrow_mut()).spec.localized = __rhs;
        {
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                if (('d' as i8) as i32) == (('s' as i8) as i32) {
                    Ptr::<i8>::from_string_literal(b"bBdoxXs")
                } else {
                    Ptr::<i8>::from_string_literal(b"bBcdoxX")
                },
            )
        };
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        if (field!(field!(this, _M_spec), type_).read() as i32) == 0 {
            field!(field!(this, _M_spec), type_).write('d' as i8);
        }
        {}
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        return {
            __write_padded_182(
                { (*text.borrow()).clone() },
                {
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                },
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if field!(field!(this, _M_spec), align).read() != 0 {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    '<' as i8
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        };
    }
    pub fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        c: i8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        return {
            std___format___integer_formatter_char___d__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(),   c .as_pointer()   , 1_usize ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
    pub fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut type_: i8 = field!(field!(this, _M_spec), type_).read();
        if (type_ as i32) == (('c' as i8) as i32) {
            let mut limit: u128 = (<i8>::MAX) as u128;
            if if negative {
                (!(true)) || (value > (limit).wrapping_add(1_u128))
            } else {
                value > limit
            } {
                {
                    __throw_format_error_166(Ptr::<i8>::from_string_literal(
                        b"format error: integer not representable as character",
                    ))
                };
            }
            let mut c: i8 = value as i8;
            return {
                std___format___integer_formatter_char___d__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , if negative {   - ( c as i32 ) as i8   } else { c } , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..131).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as i8) as i32))
            || ((type_ as i32) == (('B' as i8) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as i8) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as i8) as i32))
                    || ((type_ as i32) == (('X' as i8) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: Ptr<i8> = {
            __write_digits_169(
                (end).clone(),
                value,
                base,
                (type_ as i32) == (('X' as i8) as i32),
            )
        };
        let mut begin: Ptr<i8> = (digits).clone();
        if (field!(field!(this, _M_spec), alternate).read())
            && (base != 10_u32)
            && (!((base == 8_u32) && (value == 0_u128)))
        {
            if base != 8_u32 {
                (*begin.prefix_dec()).write(type_);
            }
            (*begin.prefix_dec()).write('0' as i8);
        }
        if negative {
            (*begin.prefix_dec()).write('-' as i8);
        } else if ((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
            || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32))
        {
            (*begin.prefix_dec()).write(field!(field!(this, _M_spec), sign).read());
        }
        return {
            __write_number_170(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        (((end).clone() - (begin).clone()) as i64) as usize,
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                ((digits - (begin).clone()) as i64) as usize,
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
    pub fn _M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = value < 0_i128;
        return {
            std___format___integer_formatter_char___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
    pub fn _M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = value < 0_u128;
        return {
            std___format___integer_formatter_char___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___d__ {
    fn default() -> Self {
        {
            std___format___integer_formatter_char___d__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___float_formatter_char_ {
    #[offset(0)]
    #[byte_size(40)]
    _M_spec: std___format___spec,
}
impl std___format___float_formatter_char_ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        {
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::sign(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '#' as i8)
        };
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '0' as i8)
        };
        (*parser.borrow_mut()).spec.zero = __rhs;
        {
            std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::precision(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), 'L' as i8)
        };
        (*parser.borrow_mut()).spec.localized = __rhs;
        {
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                Ptr::<i8>::from_string_literal(b"aAeEfFgG"),
            )
        };
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        return { (*parser.borrow()).first.clone() };
    }
    fn _M_type(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            (((field!(field!(this, _M_spec), type_).read() as i32) - (('A' as i8) as i32))
                + (('a' as i8) as i32)) as i8
        } else {
            field!(field!(this, _M_spec), type_).read()
        };
    }
    fn _M_complete(
        this: LvalueRef<Const<Self>>,
        text: LvalueRef<Vec<i8>>,
        mut prefix: usize,
        mut precision: usize,
    ) {
        let this = this.const_cast();
        let text = text.as_pointer();
        let mut exponent: usize = {
            let mut __tmp_146 = {
                if (({
                    std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone()))
                }) as i32)
                    == (('a' as i8) as i32)
                {
                    'p' as i8
                } else {
                    'e' as i8
                }
            };
            (*text.upgrade().deref()).find_chars(&[__tmp_146], 0_usize)
        };
        if exponent == usize::MAX {
            exponent = {
                let mut __tmp_147 = {
                    if (({
                        std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone()))
                    }) as i32)
                        == (('a' as i8) as i32)
                    {
                        'P' as i8
                    } else {
                        'E' as i8
                    }
                };
                (*text.upgrade().deref()).find_chars(&[__tmp_147], 0_usize)
            };
        }
        if exponent == usize::MAX {
            exponent = (*text.upgrade().deref()).len() - 1;
        }
        let mut digits: usize = 0_usize;
        let mut significant: bool = false;
        let mut point: bool = false;
        {
            let mut i: usize = prefix;
            'loop_: while i < exponent {
                'for_body: {
                    if ((index!(text, i).read()) as i32) == (('.' as i8) as i32) {
                        point = true;
                    } else {
                        significant = (significant)
                            || (((index!(text, i).read()) as i32) != (('0' as i8) as i32));
                        digits = { (digits).wrapping_add(significant as usize) };
                    }
                }
                i.prefix_inc();
            }
        }
        if !(significant) {
            digits = 1_usize;
        }
        let added: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_added = DestroyGuard::new(&added);
        if !(point) {
            added.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('.' as i8);
                (*__b0).push(0)
            });
        }
        if (({ std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone())) })
            as i32)
            == (('g' as i8) as i32)
        {
            'loop_: while digits < precision {
                'for_body: {
                    added.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push('0' as i8);
                        (*__b0).push(0)
                    });
                }
                digits.prefix_inc();
            }
        }
        {
            let mut __tmp_148 = { (*added.borrow()).clone() };
            text.with_mut(|__v: &mut Vec<i8>| __v.insert_chars(exponent, (__tmp_148).chars()));
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut precision: usize = if field!(field!(this, _M_spec), has_precision).read() {
            {
                std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
            }
        } else {
            6_usize
        };
        object!(text, Vec<i8>, |text| ({
            std___format___float_formatter_char_::_M_convert_4_float(
                LvalueRef::bind(this.clone()),
                text.clone(),
                value,
                precision as i32,
            )
        }));
        if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            {
                let __begin4: Value<RandomAccessIterator<i8>> =
                    Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())));
                let __end4: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                    RandomAccessIterator::Vec((text.decay()).to_last()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin4.as_pointer()).bind_lvalue(),
                    (__end4.as_pointer()).bind_lvalue_const(),
                ) {
                    let c: Ptr<i8> =
                        (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    if (((c.read()) as i32) >= (('a' as i8) as i32))
                        && (((c.read()) as i32) <= (('z' as i8) as i32))
                    {
                        c.write(
                            ((((c.read()) as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32))
                                as i8,
                        );
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && (((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
                || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32)))
        {
            {
                temporary!(__tmp_149: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_149,
                            Constructor::construct(
                                __tmp_149.as_pointer(),
                                (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    text.decay()
                                ))))
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_185(
                            __v.as_pointer(),
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_149.as_pointer()),
                            field!(field!(this, _M_spec), sign).read(),
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((*text.borrow()).len() <= 1))
            && ((({ (*text.borrow())[0_usize] } as i32) == (('-' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == (('+' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == ((' ' as i8) as i32))))
            as usize;
        if (field!(field!(this, _M_spec), alternate).read()) && ((value).is_finite()) {
            {
                std___format___float_formatter_char_::_M_complete(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    precision,
                )
            };
        }
        return {
            __write_number_170(
                { basic_string_convert_168(LvalueRef::bind(text.as_pointer())) },
                prefix,
                (value).is_finite(),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
    pub fn _M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut precision: usize = if field!(field!(this, _M_spec), has_precision).read() {
            {
                std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
            }
        } else {
            6_usize
        };
        object!(text, Vec<i8>, |text| ({
            std___format___float_formatter_char_::_M_convert_4_double(
                LvalueRef::bind(this.clone()),
                text.clone(),
                value,
                precision as i32,
            )
        }));
        if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            {
                let __begin4: Value<RandomAccessIterator<i8>> =
                    Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())));
                let __end4: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                    RandomAccessIterator::Vec((text.decay()).to_last()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin4.as_pointer()).bind_lvalue(),
                    (__end4.as_pointer()).bind_lvalue_const(),
                ) {
                    let c: Ptr<i8> =
                        (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    if (((c.read()) as i32) >= (('a' as i8) as i32))
                        && (((c.read()) as i32) <= (('z' as i8) as i32))
                    {
                        c.write(
                            ((((c.read()) as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32))
                                as i8,
                        );
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && (((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
                || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32)))
        {
            {
                temporary!(__tmp_150: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_150,
                            Constructor::construct(
                                __tmp_150.as_pointer(),
                                (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    text.decay()
                                ))))
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_185(
                            __v.as_pointer(),
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_150.as_pointer()),
                            field!(field!(this, _M_spec), sign).read(),
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((*text.borrow()).len() <= 1))
            && ((({ (*text.borrow())[0_usize] } as i32) == (('-' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == (('+' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == ((' ' as i8) as i32))))
            as usize;
        if (field!(field!(this, _M_spec), alternate).read()) && ((value).is_finite()) {
            {
                std___format___float_formatter_char_::_M_complete(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    precision,
                )
            };
        }
        return {
            __write_number_170(
                { basic_string_convert_168(LvalueRef::bind(text.as_pointer())) },
                prefix,
                (value).is_finite(),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
    pub fn _M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut precision: usize = if field!(field!(this, _M_spec), has_precision).read() {
            {
                std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
            }
        } else {
            6_usize
        };
        object!(text, Vec<i8>, |text| ({
            std___format___float_formatter_char_::_M_convert_4_long_double(
                LvalueRef::bind(this.clone()),
                text.clone(),
                value,
                precision as i32,
            )
        }));
        if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            {
                let __begin4: Value<RandomAccessIterator<i8>> =
                    Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())));
                let __end4: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                    RandomAccessIterator::Vec((text.decay()).to_last()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin4.as_pointer()).bind_lvalue(),
                    (__end4.as_pointer()).bind_lvalue_const(),
                ) {
                    let c: Ptr<i8> =
                        (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    if (((c.read()) as i32) >= (('a' as i8) as i32))
                        && (((c.read()) as i32) <= (('z' as i8) as i32))
                    {
                        c.write(
                            ((((c.read()) as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32))
                                as i8,
                        );
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && (((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
                || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32)))
        {
            {
                temporary!(__tmp_151: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_151,
                            Constructor::construct(
                                __tmp_151.as_pointer(),
                                (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    text.decay()
                                ))))
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_185(
                            __v.as_pointer(),
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_151.as_pointer()),
                            field!(field!(this, _M_spec), sign).read(),
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((*text.borrow()).len() <= 1))
            && ((({ (*text.borrow())[0_usize] } as i32) == (('-' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == (('+' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == ((' ' as i8) as i32))))
            as usize;
        if (field!(field!(this, _M_spec), alternate).read()) && ((value).is_finite()) {
            {
                std___format___float_formatter_char_::_M_complete(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    precision,
                )
            };
        }
        return {
            __write_number_170(
                { basic_string_convert_168(LvalueRef::bind(text.as_pointer())) },
                prefix,
                (value).is_finite(),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
    fn _M_convert_4_float(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut value: f32,
        mut precision: i32,
    ) {
        let this = this.const_cast();
        let mut type_: i8 =
            { std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone())) };
        let mut format: std_chars_format = if (type_ as i32) == (('a' as i8) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as i8) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as i8) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    text.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((size) as usize, 0);
                        (*__b0).push(0)
                    });
                    let mut begin: Ptr<i8> = text.decay();
                    let mut end: Ptr<i8> = begin.offset((size) as isize);
                    let mut result: std_to_chars_result =
                        if (field!(field!(this, _M_spec), has_precision).read())
                            || (((type_ as i32) != 0) && ((type_ as i32) != (('a' as i8) as i32)))
                        {
                            {
                                to_chars_152(
                                    (begin).clone(),
                                    (end).clone(),
                                    value,
                                    format,
                                    precision,
                                )
                            }
                        } else {
                            if (type_ as i32) == (('a' as i8) as i32) {
                                { to_chars_151((begin).clone(), (end).clone(), value, format) }
                            } else {
                                { to_chars_150((begin).clone(), (end).clone(), value) }
                            }
                        };
                    if result.ec == <std_errc>::default() {
                        {
                            let mut __tmp_152 =
                                { (((result.ptr).clone() - (begin).clone()) as i64) as usize };
                            text.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).resize((__tmp_152) as usize, 0);
                                (*__b0).push(0)
                            })
                        };
                        __return.write((*text.borrow_mut()).take_chars());
                        return;
                    }
                }
                size = { (size).wrapping_mul(4_usize) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _M_convert_4_double(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.const_cast();
        let mut type_: i8 =
            { std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone())) };
        let mut format: std_chars_format = if (type_ as i32) == (('a' as i8) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as i8) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as i8) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    text.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((size) as usize, 0);
                        (*__b0).push(0)
                    });
                    let mut begin: Ptr<i8> = text.decay();
                    let mut end: Ptr<i8> = begin.offset((size) as isize);
                    let mut result: std_to_chars_result =
                        if (field!(field!(this, _M_spec), has_precision).read())
                            || (((type_ as i32) != 0) && ((type_ as i32) != (('a' as i8) as i32)))
                        {
                            {
                                to_chars_155(
                                    (begin).clone(),
                                    (end).clone(),
                                    value,
                                    format,
                                    precision,
                                )
                            }
                        } else {
                            if (type_ as i32) == (('a' as i8) as i32) {
                                { to_chars_154((begin).clone(), (end).clone(), value, format) }
                            } else {
                                { to_chars_153((begin).clone(), (end).clone(), value) }
                            }
                        };
                    if result.ec == <std_errc>::default() {
                        {
                            let mut __tmp_153 =
                                { (((result.ptr).clone() - (begin).clone()) as i64) as usize };
                            text.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).resize((__tmp_153) as usize, 0);
                                (*__b0).push(0)
                            })
                        };
                        __return.write((*text.borrow_mut()).take_chars());
                        return;
                    }
                }
                size = { (size).wrapping_mul(4_usize) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _M_convert_4_long_double(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.const_cast();
        let mut type_: i8 =
            { std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone())) };
        let mut format: std_chars_format = if (type_ as i32) == (('a' as i8) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as i8) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as i8) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    text.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((size) as usize, 0);
                        (*__b0).push(0)
                    });
                    let mut begin: Ptr<i8> = text.decay();
                    let mut end: Ptr<i8> = begin.offset((size) as isize);
                    let mut result: std_to_chars_result =
                        if (field!(field!(this, _M_spec), has_precision).read())
                            || (((type_ as i32) != 0) && ((type_ as i32) != (('a' as i8) as i32)))
                        {
                            {
                                to_chars_158(
                                    (begin).clone(),
                                    (end).clone(),
                                    value,
                                    format,
                                    precision,
                                )
                            }
                        } else {
                            if (type_ as i32) == (('a' as i8) as i32) {
                                { to_chars_157((begin).clone(), (end).clone(), value, format) }
                            } else {
                                { to_chars_156((begin).clone(), (end).clone(), value) }
                            }
                        };
                    if result.ec == <std_errc>::default() {
                        {
                            let mut __tmp_154 =
                                { (((result.ptr).clone() - (begin).clone()) as i64) as usize };
                            text.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).resize((__tmp_154) as usize, 0);
                                (*__b0).push(0)
                            })
                        };
                        __return.write((*text.borrow_mut()).take_chars());
                        return;
                    }
                }
                size = { (size).wrapping_mul(4_usize) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std___format___float_formatter_char_ {
    fn default() -> Self {
        {
            std___format___float_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub type std___format___kind = i32;
pub const std___format___kind_none: std___format___kind = 0;
pub const std___format___kind_boolean: std___format___kind = 1;
pub const std___format___kind_character: std___format___kind = 2;
pub const std___format___kind_integer: std___format___kind = 3;
pub const std___format___kind_unsigned_integer: std___format___kind = 4;
pub const std___format___kind_long_integer: std___format___kind = 5;
pub const std___format___kind_unsigned_long_integer: std___format___kind = 6;
pub const std___format___kind_widest_integer: std___format___kind = 7;
pub const std___format___kind_unsigned_widest_integer: std___format___kind = 8;
pub const std___format___kind_single: std___format___kind = 9;
pub const std___format___kind_real: std___format___kind = 10;
pub const std___format___kind_long_real: std___format___kind = 11;
pub const std___format___kind_c_string: std___format___kind = 12;
pub const std___format___kind_string: std___format___kind = 13;
pub const std___format___kind_pointer: std___format___kind = 14;
pub const std___format___kind_handle: std___format___kind = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(224)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { #[offset(0)] #[byte_size(224)] #[array_len(2)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : (0..2).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(112)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { #[offset(0)] #[byte_size(112)] #[array_len(1)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : (0..1).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }pub fn make_format_args_186 ( args_0: LvalueRef<i64 >, args_1: LvalueRef<i64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_long ( LvalueRef ::bind ( (args_0 ).clone() ) , ) }   ,   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_long ( LvalueRef ::bind ( (args_1 ).clone() ) , ) }   , ] ) , } ;
}pub fn make_format_args_187 ( args: LvalueRef<i64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : Box::<[_]>::from( [   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_long ( LvalueRef ::bind ( (args ).clone() ) , ) }   , ] ) , } ;
}pub fn make_format_args_188 ( args: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : Box::<[_]>::from( [   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args ).clone() ) , ) }   , ] ) , } ;
}pub fn make_format_args_189 ( args: LvalueRef<u32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : Box::<[_]>::from( [   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_unsigned_int ( LvalueRef ::bind ( (args ).clone() ) , ) }   , ] ) , } ;
}pub fn make_format_args_190 ( args_0: LvalueRef<Ptr< i8 > >, args_1: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_char_ptr ( LvalueRef ::bind ( (args_0 ).clone() ) , ) }   ,   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_1 ).clone() ) , ) }   , ] ) , } ;
}pub fn make_format_args_191 ( args_0: LvalueRef<i64 >, args_1: LvalueRef<Const<u32 >>, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.const_cast();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_long ( LvalueRef ::bind ( (args_0 ).clone() ) , ) }   ,   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_unsigned_int ( LvalueRef ::bind ( (args_1 ).clone() ) , ) }   , ] ) , } ;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___format___runtime_string_char_ {
    #[offset(0)]
    #[byte_size(16)]
    pub _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std___format___runtime_string_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___format___runtime_string_char_ {
    fn default() -> Self {
        {
            std___format___runtime_string_char_ {
                _M_text: <std_basic_string_view_char__std_char_traits_char__>::default(),
            }
        }
    }
}
pub fn __format_to_192(
    out: LvalueRef<Vec<i8>>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
    mut loc: Ptr<i8>,
) {
    let out = out.as_pointer();
    object!(
        parse,
        std_basic_format_parse_context_char_::constructor_1((format).clone(), 0_usize)
    );
    object!(context, std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::constructor_1((args ).clone() ,   { back_inserter_124 ( LvalueRef ::bind ( (out ).clone() ) , ) }   , (loc ).clone() ));
    'loop_: while ({
        std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer()))
    }) != ({
        std_basic_format_parse_context_char_::end(LvalueRef::bind(parse.as_pointer()))
    }) {
        let mut it: Ptr<i8> =
            { std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer())) };
        let mut c: i8 = it.read();
        if ((c as i32) != (('{' as i8) as i32)) && ((c as i32) != (('}' as i8) as i32)) {
            {
                let mut __tmp_155 = { c };
                out.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_155);
                    (*__b0).push(0)
                })
            };
            {
                std_basic_format_parse_context_char_::advance_to(
                    LvalueRef::bind(parse.as_pointer()),
                    it.offset((1) as isize),
                )
            };
            continue 'loop_;
        }
        it.prefix_inc();
        if ({ (it).clone() } != {
            { std_basic_format_parse_context_char_::end(LvalueRef::bind(parse.as_pointer())) }
        }) && ({ (it.read()) as i32 } == { c as i32 })
        {
            {
                let mut __tmp_156 = { c };
                out.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_156);
                    (*__b0).push(0)
                })
            };
            {
                std_basic_format_parse_context_char_::advance_to(
                    LvalueRef::bind(parse.as_pointer()),
                    it.offset((1) as isize),
                )
            };
            continue 'loop_;
        }
        if (c as i32) == (('}' as i8) as i32) {
            {
                __throw_format_error_166(Ptr::<i8>::from_string_literal(
                    b"format error: unmatched \'}\' in format string",
                ))
            };
        }
        if {
            temporary!(__tmp_157: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                {
                    std_basic_string_view_char__std_char_traits_char__::find_45(
                        LvalueRef::bind(temporary!(
                            __tmp_157,
                            std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                                __tmp_157.as_pointer(),
                                (it).clone(),
                                {
                                    std_basic_format_parse_context_char_::end(LvalueRef::bind(
                                        parse.as_pointer(),
                                    ))
                                }
                            )
                        )),
                        '}' as i8,
                        0_usize,
                    )
                }
            } == { 18446744073709551615 as usize })
        } {
            {
                __unmatched_left_brace_172()
            };
        }
        let mut id: usize = 0_usize;
        if (((it.read()) as i32) == (('}' as i8) as i32))
            || (((it.read()) as i32) == ((':' as i8) as i32))
        {
            id = {
                std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(
                    parse.as_pointer(),
                ))
            };
        } else {
            {
                std_basic_format_parse_context_char_::advance_to(
                    LvalueRef::bind(parse.as_pointer()),
                    (it).clone(),
                )
            };
            object!(
                parser,
                std___format___spec_parser_char_::constructor_1(LvalueRef::bind(
                    parse.as_pointer()
                ))
            );
            id = { std___format___spec_parser_char_::arg_id(LvalueRef::bind(parser.as_pointer())) };
            it = { (*parser.borrow()).first.clone() };
            if ({ (it).clone() } == {
                { std_basic_format_parse_context_char_::end(LvalueRef::bind(parse.as_pointer())) }
            }) || ((((it.read()) as i32) != (('}' as i8) as i32))
                && (((it.read()) as i32) != ((':' as i8) as i32)))
            {
                {
                    __invalid_arg_id_171()
                };
            }
        }
        if ((it.read()) as i32) == ((':' as i8) as i32) {
            it.prefix_inc();
        }
        ({
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(parse.as_pointer()),
                (it).clone(),
            )
        });
        {
            temporary!(__tmp_158: Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_format ( LvalueRef::bind(temporary!(__tmp_158 = Rc::new(RefCell::new(  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(context .as_pointer() ) , id , ) }   )))) , LvalueRef ::bind ( parse .as_pointer() ) , LvalueRef ::bind ( context .as_pointer() ) , )
            }
        };
        if (({ std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer())) })
            == ({ std_basic_format_parse_context_char_::end(LvalueRef::bind(parse.as_pointer())) }))
            || (((({
                std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer()))
            })
            .read()) as i32)
                != (('}' as i8) as i32))
        {
            {
                __unmatched_left_brace_172()
            };
        }
        ({
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(parse.as_pointer()),
                ({
                    std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer()))
                })
                .offset((1) as isize),
            )
        });
    }
}
impl std_basic_format_string_char__long_ref__long_ref_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__long_ref__long_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__long_ref__long_ref_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__long_ref_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
impl std_basic_format_string_char__long_ref_ {
    pub fn constructor_1_2(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__long_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__long_ref_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__int_ref_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int_ref_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__long_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
impl std_basic_format_string_char__long_ {
    pub fn constructor_1_2(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__long_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__long_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__unsigned_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__unsigned_int_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__unsigned_int_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__const_char_ptr__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__const_char_ptr__int_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__const_char_ptr__int_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__long__const_unsigned_int_ref_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__long__const_unsigned_int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__long__const_unsigned_int_ref_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
pub fn vformat_193(
    __return: Ptr<Vec<i8>>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let out: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_out = DestroyGuard::new(&out);
    {
        __format_to_192(
            LvalueRef::bind(out.as_pointer()),
            (format).clone(),
            (args).clone(),
            Ptr::<i8>::null(),
        )
    };
    __return.write((*out.borrow_mut()).take_chars());
    return;
}
pub fn format_194(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__long_ref__long_ref_,
    args_1: LvalueRef<i64>,
    args_2: LvalueRef<i64>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let format: Value<std_basic_format_string_char__long_ref__long_ref_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_159: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            vformat_193(
                __return.clone(),
                {
                    std_basic_format_string_char__long_ref__long_ref_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                },
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_159 = Rc::new(RefCell::new(  { make_format_args_186 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) }   ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
    return;
}
pub fn format_195(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__long_ref_,
    args: LvalueRef<i64>,
) {
    let args = args.as_pointer();
    let format: Value<std_basic_format_string_char__long_ref_> = Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_160: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            vformat_193(
                __return.clone(),
                {
                    std_basic_format_string_char__long_ref_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                },
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_160 = Rc::new(RefCell::new(  { make_format_args_187 ( LvalueRef ::bind ( (args ).clone() ) , ) }   ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
    return;
}
pub fn format_196(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__int_ref_,
    args: LvalueRef<i32>,
) {
    let args = args.as_pointer();
    let format: Value<std_basic_format_string_char__int_ref_> = Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_161: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            vformat_193(
                __return.clone(),
                {
                    std_basic_format_string_char__int_ref_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                },
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_161 = Rc::new(RefCell::new(  { make_format_args_188 ( LvalueRef ::bind ( (args ).clone() ) , ) }   ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
    return;
}
pub fn format_197(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__long_,
    args: RvalueRef<i64>,
) {
    let args = args.as_pointer();
    let format: Value<std_basic_format_string_char__long_> = Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_162: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            vformat_193(
                __return.clone(),
                { std_basic_format_string_char__long_::get(LvalueRef::bind(format.as_pointer())) },
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_162 = Rc::new(RefCell::new(  { make_format_args_187 ( LvalueRef ::bind ( (args ).clone() ) , ) }   ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
    return;
}
pub fn format_198(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__unsigned_int_,
    args: RvalueRef<u32>,
) {
    let args = args.as_pointer();
    let format: Value<std_basic_format_string_char__unsigned_int_> = Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_163: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            vformat_193(
                __return.clone(),
                {
                    std_basic_format_string_char__unsigned_int_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                },
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_163 = Rc::new(RefCell::new(  { make_format_args_189 ( LvalueRef ::bind ( (args ).clone() ) , ) }   ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
    return;
}
pub fn format_199(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__const_char_ptr__int_,
    args_1: RvalueRef<Ptr<i8>>,
    args_2: RvalueRef<i32>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let format: Value<std_basic_format_string_char__const_char_ptr__int_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_164: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            vformat_193(
                __return.clone(),
                {
                    std_basic_format_string_char__const_char_ptr__int_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                },
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_164 = Rc::new(RefCell::new(  { make_format_args_190 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) }   ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
    return;
}
pub fn format_200(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__long__const_unsigned_int_ref_,
    args_1: RvalueRef<i64>,
    args_2: LvalueRef<Const<u32>>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let format: Value<std_basic_format_string_char__long__const_unsigned_int_ref_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_165: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            vformat_193(
                __return.clone(),
                {
                    std_basic_format_string_char__long__const_unsigned_int_ref_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                },
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_165 = Rc::new(RefCell::new(  { make_format_args_191 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) }   ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
    return;
}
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
            temporary!(__tmp_167: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_166: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_166,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_166.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_167 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_166.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_169: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_168: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_168,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_168.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_169 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_168.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_pointer();
        let mut old: std_chrono_day = *this.upgrade().deref();
        {
            temporary!(__tmp_171: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_170: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_170,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_170.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_171 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_170.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_pointer();
        let mut old: std_chrono_day = *this.upgrade().deref();
        {
            temporary!(__tmp_173: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_172: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_172,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_172.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_173 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_172.as_pointer()),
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
            temporary!(__tmp_175: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_174: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_174,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_174.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_175 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_174.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_177: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_176: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_176,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_176.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_177 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_176.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_pointer();
        let mut old: std_chrono_month = *this.upgrade().deref();
        {
            temporary!(__tmp_179: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_178: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_178,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_178.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_179 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_178.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_pointer();
        let mut old: std_chrono_month = *this.upgrade().deref();
        {
            temporary!(__tmp_181: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_180: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_180,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_180.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_181 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_180.as_pointer()),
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
            temporary!(__tmp_183: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_182: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_182,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_182.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_183 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_182.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_11(this: LvalueRef<Self>) -> LvalueRef<std_chrono_year> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_185: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_184: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_184,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_184.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_185 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_184.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_pointer();
        let mut old: std_chrono_year = *this.upgrade().deref();
        {
            temporary!(__tmp_187: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_186: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_186,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_186.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_187 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_186.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_13(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_pointer();
        let mut old: std_chrono_year = *this.upgrade().deref();
        {
            temporary!(__tmp_189: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_188: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_188,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_188.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_189 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_188.as_pointer()),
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
pub fn operator_add_201(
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
        field!(this, value_).write({ temporary!(__tmp_190: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_weekday::__of (   { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_190 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) }   )))) , ) }   , ) }   } );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        field!(this, value_).write({ temporary!(__tmp_191: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_weekday::__of (   { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_191 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) }   )))) , ) }   , ) }   } );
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
            temporary!(__tmp_193: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_192: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_192,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_192.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_193 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_192.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_10(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_195: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_194: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_194,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_194.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_195 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_194.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_11(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_pointer();
        let mut old: std_chrono_weekday = *this.upgrade().deref();
        {
            temporary!(__tmp_197: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_196: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_196,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_196.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_197 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_196.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_pointer();
        let mut old: std_chrono_weekday = *this.upgrade().deref();
        {
            temporary!(__tmp_199: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_198: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_198,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_198.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_199 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_198.as_pointer()),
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
            temporary!(__tmp_201: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_200: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_200,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                        __tmp_200.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_201 = Rc::new(RefCell::new(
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
                    LvalueRef::bind(__tmp_200.as_pointer()),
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
pub fn operator_sub_202(
    a: LvalueRef<Const<std_chrono_weekday>>,
    b: LvalueRef<Const<std_chrono_weekday>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_202: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_3(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_202 = Rc::new(RefCell::new(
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(2)]
pub struct std_chrono_month_day {
    #[offset(0)]
    #[byte_size(1)]
    month_: std_chrono_month,
    #[offset(1)]
    #[byte_size(1)]
    day_: std_chrono_day,
}
impl std_chrono_month_day {
    pub fn constructor_2(
        this: Ptr<Self>,
        m: LvalueRef<Const<std_chrono_month>>,
        d: LvalueRef<Const<std_chrono_day>>,
    ) {
        let m = m.const_cast();
        let d = d.const_cast();
        field!(this, month_).write(m.read());
        field!(this, day_).write(d.read());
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
        if (!({ std_chrono_month::ok(LvalueRef::bind(field_ptr!(this, month_))) }))
            || (!({ std_chrono_day::ok(LvalueRef::bind(field_ptr!(this, day_))) }))
        {
            return false;
        }
        let mut m: u32 = { std_chrono_month::to_u32(LvalueRef::bind(field_ptr!(this, month_))) };
        return ({ std_chrono_day::to_u32(LvalueRef::bind(field_ptr!(this, day_))) })
            <= (if m == 2_u32 {
                29_u32
            } else {
                if (m == 4_u32) || (m == 6_u32) || (m == 9_u32) || (m == 11_u32) {
                    30_u32
                } else {
                    31_u32
                }
            });
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_month_day>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({
            std_chrono_month::operator_eq(
                LvalueRef::bind(field_ptr!(this, month_)),
                LvalueRef::bind(field_ptr!(_a0, month_)),
            )
        }) && ({
            std_chrono_day::operator_eq(
                LvalueRef::bind(field_ptr!(this, day_)),
                LvalueRef::bind(field_ptr!(_a0, day_)),
            )
        });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month_day>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return if !({
            std_chrono_month::operator_eq(
                LvalueRef::bind(field_ptr!(this, month_)),
                LvalueRef::bind(field_ptr!(other, month_)),
            )
        }) {
            {
                std_chrono_month::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, month_)),
                    LvalueRef::bind(field_ptr!(other, month_)),
                )
            }
        } else {
            {
                std_chrono_day::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, day_)),
                    LvalueRef::bind(field_ptr!(other, day_)),
                )
            }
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
pub fn operator_add_203(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    let mut m: i64 = {
        temporary!(__tmp_203: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            (({
                std_chrono_month::to_u32(LvalueRef::bind(temporary!(
                    __tmp_203 = Rc::new(RefCell::new({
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
        temporary!(__tmp_205: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_204: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_206: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_204,
                    std_chrono_year::constructor_2(
                        __tmp_204.as_pointer(),
                        ({
                            ({
                                std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                                    __tmp_205 = Rc::new(RefCell::new({
                                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                                    }))
                                )))
                            }) as i64
                        } + { y }) as i32
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_206,
                    std_chrono_month::constructor_2(
                        __tmp_206.as_pointer(),
                        ((m - (y * 12_i64)) + 1_i64) as u32
                    )
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_204(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_208: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_207: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_209: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_207 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_208 = Rc::new(RefCell::new({
                                std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                            }))
                        );
                        operator_add_201(
                            LvalueRef::bind(__tmp_208.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_209 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_205(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_211: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_210: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_210,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_210.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_211 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_203(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_210.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_206(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_213: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_212: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_212,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_212.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_213 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_204(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_212.as_pointer()),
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
            operator_add_203(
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
            operator_sub_205(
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
            operator_add_204(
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
            operator_sub_206(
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
        this.write ( { temporary!(__tmp_214: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::__of (   { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_214 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) }   )))) , ) }   , ) }   } ) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        this.write ( { temporary!(__tmp_215: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::__of (   { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_215 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) }   )))) , ) }   , ) }   } ) ;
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
            temporary!(__tmp_217: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_216: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_216, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(__tmp_216.as_pointer(), LvalueRef::bind(temporary!(__tmp_217 = Rc::new(RefCell::new(  ( ( era * 146097_i64 ) + n ) - 719468_i64   ))) )) ) )) ;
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
            temporary!(__tmp_219: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_218: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_218 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_219 = Rc::new(RefCell::new(  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind((this ).clone()) , ) }   )))) , ) }   ))) )) ;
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
            temporary!(__tmp_220: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_221: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_222: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_year_month_day> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_year_month_day::constructor_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_220,
                        std_chrono_year::constructor_2(
                            __tmp_220.as_pointer(),
                            ((y + (era * 400_i64)) + ((if m >= 10_i64 { 1 } else { 0 }) as i64))
                                as i32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_221,
                        std_chrono_month::constructor_2(
                            __tmp_221.as_pointer(),
                            if m < 10_i64 { m + 3_i64 } else { m - 9_i64 } as u32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_222,
                        std_chrono_day::constructor_2(__tmp_222.as_pointer(), d as u32)
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
pub fn operator_add_207(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_224: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_225: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_223: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_223,
                std_chrono_year_month::constructor_2(
                    __tmp_223.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_224 = Rc::new(RefCell::new({
                            std_chrono_year_month_day::year(LvalueRef::bind((a).clone()))
                        }))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_225 = Rc::new(RefCell::new({
                            std_chrono_year_month_day::month(LvalueRef::bind((a).clone()))
                        }))
                    ))
                )
            );
            operator_add_203(
                LvalueRef::bind(__tmp_223.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        }
    }));
    return {
        temporary!(__tmp_226: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_227: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_228: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_226 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_227 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_228 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::day(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_208(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_230: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_229: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_231: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_232: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_229 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_230 = Rc::new(RefCell::new({
                                std_chrono_year_month_day::year(LvalueRef::bind((a).clone()))
                            }))
                        );
                        operator_add_201(
                            LvalueRef::bind(__tmp_230.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_231 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_232 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::day(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_209(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_234: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_233: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_233,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_233.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_234 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_207(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_233.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_210(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_236: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_235: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_235,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_235.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_236 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_208(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_235.as_pointer()),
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
            operator_add_207(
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
            operator_sub_209(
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
            operator_add_208(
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
            operator_sub_210(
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
            temporary!(__tmp_237: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_day> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_day::constructor_2(__v.as_pointer(), {
                    temporary!(
                        __tmp_237 = Rc::new(RefCell::new({
                            std_chrono_month_day_last::month(LvalueRef::bind(field_ptr!(
                                this, last_
                            )))
                        }))
                    );
                    std_chrono_year_month_day::__last(
                        LvalueRef::bind(field_ptr!(this, year_)),
                        LvalueRef::bind(__tmp_237.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }    pub fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.const_cast();
        return {
            temporary!(__tmp_239: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_240: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_238: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_238, std_chrono_year_month_day::constructor_2(__tmp_238.as_pointer(), LvalueRef::bind(field_ptr!(this , year_) ), LvalueRef::bind(temporary!(__tmp_239 = Rc::new(RefCell::new(  { std_chrono_month_day_last::month ( LvalueRef::bind(field_ptr!(this , last_) ) , ) }   ))) ), LvalueRef::bind(temporary!(__tmp_240 = Rc::new(RefCell::new(  { std_chrono_year_month_day_last::day ( LvalueRef::bind(this.clone()) , ) }   ))) )) )) , )
            }
        };
    }
    pub fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____11(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.const_cast();
        return {
            temporary!(__tmp_242: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_241: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_241 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_242 = Rc::new(RefCell::new(  { std_chrono_year_month_day_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind((this ).clone()) , ) }   )))) , ) }   ))) )) ;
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
            temporary!(__tmp_243: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_244: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chrono_year_month_weekday::constructor_5(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_243,
                    std_chrono_year_month_day::constructor_3(
                        __tmp_243.as_pointer(),
                        LvalueRef::bind((date).clone())
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_244,
                    std_chrono_weekday::constructor_3(
                        __tmp_244.as_pointer(),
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
            temporary!(__tmp_245: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_246: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chrono_year_month_weekday::constructor_5(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_245,
                    std_chrono_year_month_day::constructor_4(
                        __tmp_245.as_pointer(),
                        LvalueRef::bind((date).clone())
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_246,
                    std_chrono_weekday::constructor_4(
                        __tmp_246.as_pointer(),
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
        let first : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_248: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_247: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_247, std_chrono_year_month_day::constructor_2(__tmp_247.as_pointer(), LvalueRef::bind(field_ptr!(this , year_) ), LvalueRef::bind(field_ptr!(this , month_) ), LvalueRef::bind(temporary!(__tmp_248, std_chrono_day::constructor_2(__tmp_248.as_pointer(), 1_u32 ) ) )) )) , ) }   } )) ;
        return {
            temporary!(__tmp_251: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_252: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_250: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_249: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_254: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_253: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_249 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_250 = Rc::new(RefCell::new({
                                temporary!(
                                    __tmp_251 = Rc::new(RefCell::new({
                                        std_chrono_year_month_weekday::weekday(LvalueRef::bind(
                                            this.clone(),
                                        ))
                                    }))
                                );
                                temporary!(
                                    __tmp_252,
                                    std_chrono_weekday::constructor_3(
                                        __tmp_252.as_pointer(),
                                        LvalueRef::bind(first.as_pointer())
                                    )
                                );
                                operator_sub_202(
                                    LvalueRef::bind(__tmp_251.as_pointer()),
                                    LvalueRef::bind(__tmp_252.as_pointer()),
                                )
                            }))
                        );
                        operator_add_116(
                            LvalueRef::bind(first.as_pointer()),
                            LvalueRef::bind(__tmp_250.as_pointer()),
                        )
                    }))
                );
                temporary!(
                    __tmp_253,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_253.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_254 = Rc::new(RefCell::new(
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
                operator_add_116(
                    LvalueRef::bind(__tmp_249.as_pointer()),
                    LvalueRef::bind(__tmp_253.as_pointer()),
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
            temporary!(__tmp_256: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_255: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_255 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_256 = Rc::new(RefCell::new(  { std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind((this ).clone()) , ) }   )))) , ) }   ))) )) ;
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
            temporary!(__tmp_259: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_258: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_257: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({ std_chrono_year_month_weekday::index(LvalueRef::bind(this.clone())) }) < 5_u32)
                || ({
                    std_chrono_month::operator_eq(
                        LvalueRef::bind(temporary!(
                            __tmp_257 = Rc::new(RefCell::new({
                                std_chrono_year_month_day::month(LvalueRef::bind(temporary!(
                                    __tmp_258,
                                    std_chrono_year_month_day::constructor_3(
                                        __tmp_258.as_pointer(),
                                        LvalueRef::bind(temporary!(
                                            __tmp_259 = Rc::new(RefCell::new({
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
            temporary!(__tmp_260: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chrono_weekday_indexed::constructor_2(
                field_ptr!(this, weekday_),
                LvalueRef::bind((day).clone()),
                ((({
                    std_chrono_day::to_u32(LvalueRef::bind(temporary!(
                        __tmp_260 = Rc::new(RefCell::new({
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
pub fn operator_add_211(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_262: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_263: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_261: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_261,
                std_chrono_year_month::constructor_2(
                    __tmp_261.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_262 = Rc::new(RefCell::new({
                            std_chrono_year_month_day_last::year(LvalueRef::bind((a).clone()))
                        }))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_263 = Rc::new(RefCell::new({
                            std_chrono_year_month_day_last::month(LvalueRef::bind((a).clone()))
                        }))
                    ))
                )
            );
            operator_add_203(
                LvalueRef::bind(__tmp_261.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        }
    }));
    return {
        temporary!(__tmp_264: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_266: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_265: Value<std_chrono_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_264 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_265,
                    std_chrono_month_day_last::constructor_1(
                        __tmp_265.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_266 = Rc::new(RefCell::new({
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
pub fn operator_add_212(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_268: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_267: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_270: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_269: Value<std_chrono_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_267 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_268 = Rc::new(RefCell::new({
                                std_chrono_year_month_day_last::year(LvalueRef::bind((a).clone()))
                            }))
                        );
                        operator_add_201(
                            LvalueRef::bind(__tmp_268.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_269,
                    std_chrono_month_day_last::constructor_1(
                        __tmp_269.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_270 = Rc::new(RefCell::new({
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
pub fn operator_sub_213(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_272: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_271: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_271,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_271.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_272 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_211(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_271.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_214(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_274: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_273: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_273,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_273.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_274 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_212(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_273.as_pointer()),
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
            operator_add_211(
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
            operator_sub_213(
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
            operator_add_212(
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
            operator_sub_214(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_add_215(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_276: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_277: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_275: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_275,
                std_chrono_year_month::constructor_2(
                    __tmp_275.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_276 = Rc::new(RefCell::new({
                            std_chrono_year_month_weekday::year(LvalueRef::bind((a).clone()))
                        }))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_277 = Rc::new(RefCell::new({
                            std_chrono_year_month_weekday::month(LvalueRef::bind((a).clone()))
                        }))
                    ))
                )
            );
            operator_add_203(
                LvalueRef::bind(__tmp_275.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        }
    }));
    return {
        temporary!(__tmp_278: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_279: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_280: Value<std_chrono_weekday_indexed > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_278 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_279 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_280 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday::weekday_indexed(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_216(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_282: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_281: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_283: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_284: Value<std_chrono_weekday_indexed > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_281 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_282 = Rc::new(RefCell::new({
                                std_chrono_year_month_weekday::year(LvalueRef::bind((a).clone()))
                            }))
                        );
                        operator_add_201(
                            LvalueRef::bind(__tmp_282.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_283 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_284 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday::weekday_indexed(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_217(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_286: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_285: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_285,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_285.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_286 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_215(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_285.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_218(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_288: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_287: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_287,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_287.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_288 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_216(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_287.as_pointer()),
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
            operator_add_215(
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
            operator_sub_217(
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
            operator_add_216(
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
            operator_sub_218(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_div_219(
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
pub fn operator_div_220(
    a: LvalueRef<Const<std_chrono_month>>,
    b: LvalueRef<Const<std_chrono_day>>,
) -> std_chrono_month_day {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        let __v: Value<std_chrono_month_day> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_month_day::constructor_2(
            __v.as_pointer(),
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_div_221(
    a: LvalueRef<Const<std_chrono_year_month>>,
    mut b: i32,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    return {
        temporary!(__tmp_289: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_290: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_291: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_289 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_290 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_291,
                    std_chrono_day::constructor_2(__tmp_291.as_pointer(), b as u32)
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_div_222(
    a: LvalueRef<Const<std_chrono_year_month>>,
    b: LvalueRef<Const<std_chrono_weekday_indexed>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_292: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_293: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_292 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_293 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind((b).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn __fractional_width_223(mut den: i64) -> u32 {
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
pub fn __pow10_224(mut n: u32) -> i64 {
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
    pub static fractional_width_225: Value<u32> =
        Rc::new(RefCell::new({ __fractional_width_223(1 as i64) }));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___ {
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
    subseconds_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___ {
    pub fn constructor_2(this: Ptr<Self>, d: std_chrono_duration_long__std_ratio_1__1__) {
        let d: Value<std_chrono_duration_long__std_ratio_1__1__> = Rc::new(RefCell::new(d));
        field!(this, negative_).write({ temporary!(__tmp_294: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));libcc2rs::is_lt(   { temporary!(__tmp_294 = Rc::new(RefCell::new(  { std_chrono_duration_long__std_ratio_1__1__::zero ( ) }   ))); operator_cmp_103 ( LvalueRef ::bind ( d .as_pointer() ) , LvalueRef ::bind ( __tmp_294.as_pointer() ) , ) }    ) } );
        field!(this, hours_).write({ temporary!(__tmp_295: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_295 = Rc::new(RefCell::new(  { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::__abs ( {  *d.borrow()   } , ) }   ))); duration_cast_79 ( LvalueRef ::bind ( __tmp_295.as_pointer() ) , ) }   } );
        field!(this, minutes_).write({ temporary!(__tmp_297: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_296: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_296 = Rc::new(RefCell::new(  { temporary!(__tmp_297 = Rc::new(RefCell::new(  { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::__abs ( {  *d.borrow()   } , ) }   ))); operator_sub_95 ( LvalueRef ::bind ( __tmp_297.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , hours_) ) , ) }   ))); duration_cast_78 ( LvalueRef ::bind ( __tmp_296.as_pointer() ) , ) }   } );
        field!(this, seconds_).write({ temporary!(__tmp_300: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_299: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_298: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_298 = Rc::new(RefCell::new(  { temporary!(__tmp_299 = Rc::new(RefCell::new(  { temporary!(__tmp_300 = Rc::new(RefCell::new(  { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::__abs ( {  *d.borrow()   } , ) }   ))); operator_sub_95 ( LvalueRef ::bind ( __tmp_300.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , hours_) ) , ) }   ))); operator_sub_96 ( LvalueRef ::bind ( __tmp_299.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , minutes_) ) , ) }   ))); duration_cast_80 ( LvalueRef ::bind ( __tmp_298.as_pointer() ) , ) }   } );
        field!(this, subseconds_).write({ temporary!(__tmp_304: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_303: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_302: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_301: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_301 = Rc::new(RefCell::new(  { temporary!(__tmp_302 = Rc::new(RefCell::new(  { temporary!(__tmp_303 = Rc::new(RefCell::new(  { temporary!(__tmp_304 = Rc::new(RefCell::new(  { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::__abs ( {  *d.borrow()   } , ) }   ))); operator_sub_95 ( LvalueRef ::bind ( __tmp_304.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , hours_) ) , ) }   ))); operator_sub_96 ( LvalueRef ::bind ( __tmp_303.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , minutes_) ) , ) }   ))); operator_sub_94 ( LvalueRef ::bind ( __tmp_302.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , seconds_) ) , ) }   ))); duration_cast_80 ( LvalueRef ::bind ( __tmp_301.as_pointer() ) , ) }   } );
    }
    pub fn is_negative(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, negative_).read();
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
    fn __abs(
        mut d: std_chrono_duration_long__std_ratio_1__1__,
    ) -> std_chrono_duration_long__std_ratio_1__1__ {
        {
            return { abs_111(d) };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static fractional_width_226: Value<u32> =
        Rc::new(RefCell::new({ __fractional_width_223(1000 as i64) }));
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
        field!(this, negative_).write({ temporary!(__tmp_305: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));libcc2rs::is_lt(   { temporary!(__tmp_305 = Rc::new(RefCell::new(  { std_chrono_duration_long__std_ratio_1__1000__::zero ( ) }   ))); operator_cmp_106 ( LvalueRef ::bind ( d .as_pointer() ) , LvalueRef ::bind ( __tmp_305.as_pointer() ) , ) }    ) } );
        field!(this, hours_).write({ temporary!(__tmp_306: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_306 = Rc::new(RefCell::new(  { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( {  *d.borrow()   } , ) }   ))); duration_cast_83 ( LvalueRef ::bind ( __tmp_306.as_pointer() ) , ) }   } );
        field!(this, minutes_).write({ temporary!(__tmp_308: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_307: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_307 = Rc::new(RefCell::new(  { temporary!(__tmp_308 = Rc::new(RefCell::new(  { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( {  *d.borrow()   } , ) }   ))); operator_sub_99 ( LvalueRef ::bind ( __tmp_308.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , hours_) ) , ) }   ))); duration_cast_84 ( LvalueRef ::bind ( __tmp_307.as_pointer() ) , ) }   } );
        field!(this, seconds_).write({ temporary!(__tmp_311: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_310: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_309: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_309 = Rc::new(RefCell::new(  { temporary!(__tmp_310 = Rc::new(RefCell::new(  { temporary!(__tmp_311 = Rc::new(RefCell::new(  { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( {  *d.borrow()   } , ) }   ))); operator_sub_99 ( LvalueRef ::bind ( __tmp_311.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , hours_) ) , ) }   ))); operator_sub_100 ( LvalueRef ::bind ( __tmp_310.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , minutes_) ) , ) }   ))); duration_cast_85 ( LvalueRef ::bind ( __tmp_309.as_pointer() ) , ) }   } );
        field!(this, subseconds_).write({ temporary!(__tmp_315: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_314: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_313: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_312: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_312 = Rc::new(RefCell::new(  { temporary!(__tmp_313 = Rc::new(RefCell::new(  { temporary!(__tmp_314 = Rc::new(RefCell::new(  { temporary!(__tmp_315 = Rc::new(RefCell::new(  { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( {  *d.borrow()   } , ) }   ))); operator_sub_99 ( LvalueRef ::bind ( __tmp_315.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , hours_) ) , ) }   ))); operator_sub_100 ( LvalueRef ::bind ( __tmp_314.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , minutes_) ) , ) }   ))); operator_sub_101 ( LvalueRef ::bind ( __tmp_313.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , seconds_) ) , ) }   ))); duration_cast_81 ( LvalueRef ::bind ( __tmp_312.as_pointer() ) , ) }   } );
    }
    pub fn is_negative(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, negative_).read();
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
            return { abs_112(d) };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static fractional_width_227: Value<u32> =
        Rc::new(RefCell::new({ __fractional_width_223(1 as i64) }));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_86400__1___ {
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
    subseconds_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_86400__1___ {}
thread_local!(
    pub static fractional_width_228: Value<u32> =
        Rc::new(RefCell::new({ __fractional_width_223(1 as i64) }));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_60__1___ {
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
    subseconds_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_60__1___ {}
thread_local!(
    pub static January_229: Value<std_chrono_month> = Rc::new(RefCell::new({
        let __v: Value<std_chrono_month> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_month::constructor_2(__v.as_pointer(), 1_u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static Sunday_230: Value<std_chrono_weekday> = Rc::new(RefCell::new({
        let __v: Value<std_chrono_weekday> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_weekday::constructor_2(__v.as_pointer(), 0_u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static Monday_231: Value<std_chrono_weekday> = Rc::new(RefCell::new({
        let __v: Value<std_chrono_weekday> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_weekday::constructor_2(__v.as_pointer(), 1_u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static Thursday_232: Value<std_chrono_weekday> = Rc::new(RefCell::new({
        let __v: Value<std_chrono_weekday> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_weekday::constructor_2(__v.as_pointer(), 4_u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static __chrono_month_233: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static __chrono_day_234: Value<i32> = Rc::new(RefCell::new(4));
);
thread_local!(
    pub static __chrono_weekday_235: Value<i32> = Rc::new(RefCell::new(8));
);
thread_local!(
    pub static __chrono_duration_236: Value<i32> = Rc::new(RefCell::new(128));
);
thread_local!(
    pub static __chrono_date_237: Value<i32> = Rc::new(RefCell::new(15));
);
thread_local!(
    pub static __chrono_date_time_238: Value<i32> = Rc::new(RefCell::new(31));
);
thread_local!(
    pub static __chrono_all_239: Value<i32> = Rc::new(RefCell::new(63));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(208)]
pub struct std___format___chrono_fields {
    #[offset(0)]
    pub parts: i32,
    #[offset(4)]
    pub is_negative: bool,
    #[offset(8)]
    pub year: i32,
    #[offset(12)]
    pub month: u32,
    #[offset(16)]
    pub day: u32,
    #[offset(20)]
    pub weekday: u32,
    #[offset(24)]
    pub days: i64,
    #[offset(32)]
    pub hours: i64,
    #[offset(40)]
    pub minutes: i64,
    #[offset(48)]
    pub seconds: i64,
    #[offset(56)]
    #[byte_size(32)]
    pub precise_seconds: Vec<i8>,
    #[offset(88)]
    #[byte_size(32)]
    pub count: Vec<i8>,
    #[offset(120)]
    #[byte_size(32)]
    pub unit: Vec<i8>,
    #[offset(152)]
    pub has_abbreviation: bool,
    #[offset(160)]
    #[byte_size(32)]
    pub abbreviation: Vec<i8>,
    #[offset(192)]
    pub has_offset: bool,
    #[offset(200)]
    pub offset: i64,
}
impl std___format___chrono_fields {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___format___chrono_fields>) {
        let _a0 = _a0.as_pointer();
        field!(this, parts).write({ (*_a0.upgrade().deref()).parts });
        field!(this, is_negative).write({ (*_a0.upgrade().deref()).is_negative });
        field!(this, year).write({ (*_a0.upgrade().deref()).year });
        field!(this, month).write({ (*_a0.upgrade().deref()).month });
        field!(this, day).write({ (*_a0.upgrade().deref()).day });
        field!(this, weekday).write({ (*_a0.upgrade().deref()).weekday });
        field!(this, days).write({ (*_a0.upgrade().deref()).days });
        field!(this, hours).write({ (*_a0.upgrade().deref()).hours });
        field!(this, minutes).write({ (*_a0.upgrade().deref()).minutes });
        field!(this, seconds).write({ (*_a0.upgrade().deref()).seconds });
        field!(this, precise_seconds)
            .write(field!(_a0, precise_seconds).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, count)
            .write(field!(_a0, count).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, unit).write(field!(_a0, unit).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, has_abbreviation).write({ (*_a0.upgrade().deref()).has_abbreviation });
        field!(this, abbreviation)
            .write(field!(_a0, abbreviation).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, has_offset).write({ (*_a0.upgrade().deref()).has_offset });
        field!(this, offset).write({ (*_a0.upgrade().deref()).offset });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, parts).write(0);
        field!(this, is_negative).write(false);
        field!(this, year).write(0);
        field!(this, month).write(0_u32);
        field!(this, day).write(0_u32);
        field!(this, weekday).write(0_u32);
        field!(this, days).write(0_i64);
        field!(this, hours).write(0_i64);
        field!(this, minutes).write(0_i64);
        field!(this, seconds).write(0_i64);
        field!(this, precise_seconds).write(vec![0]);
        field!(this, count).write(vec![0]);
        field!(this, unit).write(vec![0]);
        field!(this, has_abbreviation).write(false);
        field!(this, abbreviation).write(vec![0]);
        field!(this, has_offset).write(false);
        field!(this, offset).write(0_i64);
    }
}
pub fn __two_digits_240(__return: Ptr<Vec<i8>>, mut n: i64) {
    let text: Value<Vec<i8>> = Rc::new(RefCell::new(
        vec!['9' as i8; (2_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    ));
    let _dtor_text = DestroyGuard::new(&text);
    if (n >= 0_i64) && (n <= 99_i64) {
        (*text.borrow_mut())[0_usize] = ((('0' as i8) as i64) + (n / 10_i64)) as i8;
        (*text.borrow_mut())[1_usize] = ((('0' as i8) as i64) + (n % 10_i64)) as i8;
    }
    __return.write((*text.borrow_mut()).take_chars());
    return;
}
pub fn __set_date_241(
    fields: LvalueRef<std___format___chrono_fields>,
    date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
) {
    let fields = fields.as_pointer();
    let date = date.const_cast();
    object!(
        ymd,
        std_chrono_year_month_day::constructor_3(LvalueRef::bind((date).clone()))
    );
    {
        temporary!(__tmp_316: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                __tmp_316 = Rc::new(RefCell::new({
                    std_chrono_year_month_day::year(LvalueRef::bind(ymd.as_pointer()))
                }))
            )))
        };
        field!(fields, year).write(__rhs)
    };
    {
        temporary!(__tmp_317: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_month::to_u32(LvalueRef::bind(temporary!(
                __tmp_317 = Rc::new(RefCell::new({
                    std_chrono_year_month_day::month(LvalueRef::bind(ymd.as_pointer()))
                }))
            )))
        };
        field!(fields, month).write(__rhs)
    };
    {
        temporary!(__tmp_318: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_day::to_u32(LvalueRef::bind(temporary!(
                __tmp_318 = Rc::new(RefCell::new({
                    std_chrono_year_month_day::day(LvalueRef::bind(ymd.as_pointer()))
                }))
            )))
        };
        field!(fields, day).write(__rhs)
    };
    {
        temporary!(__tmp_319: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_weekday::c_encoding(LvalueRef::bind(temporary!(
                __tmp_319,
                std_chrono_weekday::constructor_3(
                    __tmp_319.as_pointer(),
                    LvalueRef::bind((date).clone())
                )
            )))
        };
        field!(fields, weekday).write(__rhs)
    };
    {
        temporary!(__tmp_320: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(temporary!(
                __tmp_320 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , )
                }))
            )))
        };
        field!(fields, days).write(__rhs)
    };
}
pub fn __set_time_242(
    fields: LvalueRef<std___format___chrono_fields>,
    time: LvalueRef<Const<std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___>>,
) {
    let fields = fields.as_pointer();
    let time = time.const_cast();
    let mut width: u32 = 0 as u32;
    let __rhs = {
        std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::is_negative(
            LvalueRef::bind((time).clone()),
        )
    };
    field!(fields, is_negative).write(__rhs);
    {
        temporary!(__tmp_321: Value<std_chrono_duration_long__std_ratio_3600__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(temporary!(
                __tmp_321 = Rc::new(RefCell::new({
                    std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::hours(
                        LvalueRef::bind((time).clone()),
                    )
                }))
            )))
        };
        field!(fields, hours).write(__rhs)
    };
    {
        temporary!(__tmp_322: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(temporary!(
                __tmp_322 = Rc::new(RefCell::new({
                    std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::minutes(
                        LvalueRef::bind((time).clone()),
                    )
                }))
            )))
        };
        field!(fields, minutes).write(__rhs)
    };
    {
        temporary!(__tmp_323: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                __tmp_323 = Rc::new(RefCell::new({
                    std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::seconds(
                        LvalueRef::bind((time).clone()),
                    )
                }))
            )))
        };
        field!(fields, seconds).write(__rhs)
    };
    {
        temporary!(__tmp_324: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            field!(fields, precise_seconds).write(
                (temporary!(__tmp_324, {
                    __two_digits_240(__tmp_324.as_pointer(), field!(fields, seconds).read())
                }))
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            );
        }
    };
    {}
}
pub fn __set_time_243(
    fields: LvalueRef<std___format___chrono_fields>,
    time: LvalueRef<Const<std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___>>,
) {
    let fields = fields.as_pointer();
    let time = time.const_cast();
    let width: Value<u32> = Rc::new(RefCell::new(3 as u32));
    let __rhs = {
        std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::is_negative(
            LvalueRef::bind((time).clone()),
        )
    };
    field!(fields, is_negative).write(__rhs);
    {
        temporary!(__tmp_325: Value<std_chrono_duration_long__std_ratio_3600__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(temporary!(
                __tmp_325 = Rc::new(RefCell::new({
                    std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::hours(
                        LvalueRef::bind((time).clone()),
                    )
                }))
            )))
        };
        field!(fields, hours).write(__rhs)
    };
    {
        temporary!(__tmp_326: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(temporary!(
                __tmp_326 = Rc::new(RefCell::new({
                    std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::minutes(
                        LvalueRef::bind((time).clone()),
                    )
                }))
            )))
        };
        field!(fields, minutes).write(__rhs)
    };
    {
        temporary!(__tmp_327: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                __tmp_327 = Rc::new(RefCell::new({
                    std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::seconds(
                        LvalueRef::bind((time).clone()),
                    )
                }))
            )))
        };
        field!(fields, seconds).write(__rhs)
    };
    {
        temporary!(__tmp_328: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            field!(fields, precise_seconds).write(
                (temporary!(__tmp_328, {
                    __two_digits_240(__tmp_328.as_pointer(), field!(fields, seconds).read())
                }))
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            );
        }
    };
    {
        {
            {
                field!(fields, precise_seconds)
                    .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&['.' as i8]));
            };
            {
                temporary!(__tmp_331: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_330: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let mut __tmp_329 = {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                temporary!(
                                    __tmp_330 = Rc::new(RefCell::new({
                                        std_chrono_duration_long__std_ratio_1__1000__::count(
                                            LvalueRef::bind(temporary!(
                                                __tmp_331 = Rc::new(RefCell::new({
                                                    std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::subseconds ( LvalueRef::bind((time ).clone()) , )
                                                }))
                                            )),
                                        )
                                    }))
                                );
                                format_200(
                                    __v.as_pointer(),
                                    {
                                        let __v: Value<std_basic_format_string_char__long__const_unsigned_int_ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        std_basic_format_string_char__long__const_unsigned_int_ref_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{:0{}}" ) ) ;
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    },
                                    RvalueRef::bind(__tmp_330.as_pointer()),
                                    LvalueRef::bind(width.as_pointer()),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    };
                    field!(fields, precise_seconds)
                        .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_329).chars()));
                }
            };
        }
    }
}
pub fn __unit_suffix_244(__return: Ptr<Vec<i8>>, num: i64, den: i64) {
    let num: Value<i64> = Rc::new(RefCell::new(num));
    let den: Value<i64> = Rc::new(RefCell::new(den));
    if (*num.borrow()) == 1_i64 {
        'switch: {
            match { *den.borrow() } {
                __v if __v == 1_i64 => {
                    __return.write({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"s")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == 10_i64 => {
                    __return.write({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ds")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == 100_i64 => {
                    __return.write({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"cs")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == 1000_i64 => {
                    __return.write({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ms")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == 1000000_i64 => {
                    __return.write({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"us")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == 1000000000_i64 => {
                    __return.write({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ns")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == 1000000000000_i64 => {
                    __return.write({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ps")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == 1000000000000000_i64 => {
                    __return.write({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"fs")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == 1000000000000000000_i64 => {
                    __return.write({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"as")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                _ => {}
            }
        };
    }
    if (*den.borrow()) != 1_i64 {
        {
            format_194(
                __return.clone(),
                {
                    let __v: Value<std_basic_format_string_char__long_ref__long_ref_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__long_ref__long_ref_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"[{}/{}]s"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                LvalueRef::bind(num.as_pointer()),
                LvalueRef::bind(den.as_pointer()),
            )
        };
        return;
    }
    'switch: {
        match { *num.borrow() } {
            __v if __v == 10_i64 => {
                __return.write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"das")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                return;
            }
            __v if __v == 100_i64 => {
                __return.write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"hs")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                return;
            }
            __v if __v == 1000_i64 => {
                __return.write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"ks")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                return;
            }
            __v if __v == 1000000_i64 => {
                __return.write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"Ms")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                return;
            }
            __v if __v == 1000000000_i64 => {
                __return.write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"Gs")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                return;
            }
            __v if __v == 1000000000000_i64 => {
                __return.write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"Ts")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                return;
            }
            __v if __v == 1000000000000000_i64 => {
                __return.write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"Ps")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                return;
            }
            __v if __v == 1000000000000000000_i64 => {
                __return.write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"Es")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                return;
            }
            __v if __v == 60_i64 => {
                __return.write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"min")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                return;
            }
            __v if __v == 3600_i64 => {
                __return.write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"h")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                return;
            }
            __v if __v == 86400_i64 => {
                __return.write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"d")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                return;
            }
            _ => {}
        }
    };
    {
        format_195(
            __return.clone(),
            {
                let __v: Value<std_basic_format_string_char__long_ref_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_format_string_char__long_ref_::constructor_1_1(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"[{}]s"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind(num.as_pointer()),
        )
    };
    return;
}
pub fn __weekday_name_245(mut day: u32) -> Ptr<i8> {
    let mut names: [Ptr<i8>; 7] = [
        Ptr::<i8>::from_string_literal(b"Sunday"),
        Ptr::<i8>::from_string_literal(b"Monday"),
        Ptr::<i8>::from_string_literal(b"Tuesday"),
        Ptr::<i8>::from_string_literal(b"Wednesday"),
        Ptr::<i8>::from_string_literal(b"Thursday"),
        Ptr::<i8>::from_string_literal(b"Friday"),
        Ptr::<i8>::from_string_literal(b"Saturday"),
    ];
    if day > 6_u32 {
        {
            __throw_format_error_166(Ptr::<i8>::from_string_literal(
                b"format error: invalid weekday",
            ))
        };
    }
    return (names[(day) as usize]).clone();
}
pub fn __month_name_246(mut month: u32) -> Ptr<i8> {
    let mut names: [Ptr<i8>; 12] = [
        Ptr::<i8>::from_string_literal(b"January"),
        Ptr::<i8>::from_string_literal(b"February"),
        Ptr::<i8>::from_string_literal(b"March"),
        Ptr::<i8>::from_string_literal(b"April"),
        Ptr::<i8>::from_string_literal(b"May"),
        Ptr::<i8>::from_string_literal(b"June"),
        Ptr::<i8>::from_string_literal(b"July"),
        Ptr::<i8>::from_string_literal(b"August"),
        Ptr::<i8>::from_string_literal(b"September"),
        Ptr::<i8>::from_string_literal(b"October"),
        Ptr::<i8>::from_string_literal(b"November"),
        Ptr::<i8>::from_string_literal(b"December"),
    ];
    if (month < 1_u32) || (month > 12_u32) {
        {
            __throw_format_error_166(Ptr::<i8>::from_string_literal(
                b"format error: invalid month",
            ))
        };
    }
    return (names[((month).wrapping_sub(1_u32)) as usize]).clone();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(240)]
pub struct std___format___chrono_writer {
    #[offset(0)]
    #[byte_size(208)]
    pub fields: std___format___chrono_fields,
    #[offset(208)]
    #[byte_size(32)]
    pub out: Vec<i8>,
}
impl std___format___chrono_writer {
    pub fn sign(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, fields), is_negative).read() {
            {
                field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&['-' as i8]));
            };
            field!(field!(this, fields), is_negative).write(false);
        }
    }
    pub fn year(this: LvalueRef<Self>, mut year: i32, mut letter: i8) {
        let this = this.as_pointer();
        let mut absolute: i32 = if year < 0 { -year } else { year };
        if (letter as i32) != (('y' as i8) as i32) {
            let mut century: i32 = absolute / 100;
            if year < 0 {
                {
                    field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&['-' as i8]));
                };
                if ((letter as i32) == (('C' as i8) as i32)) && ((century * 100) != absolute) {
                    century.prefix_inc();
                }
            }
            if century >= 100 {
                {
                    let mut __tmp_332 = {
                        i32::format_into(century / 100, &mut std::fmt::NumBuffer::new())
                            .bytes()
                            .map(|__b| __b as i8)
                            .chain([0])
                            .collect::<Vec<_>>()
                    };
                    field!(this, out)
                        .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_332).chars()));
                };
                century %= 100;
            }
            {
                let mut __tmp_333 = {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        {
                            __two_digits_240(__v.as_pointer(), century as i64)
                        };
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                };
                field!(this, out)
                    .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_333).chars()));
            };
        }
        if (letter as i32) != (('C' as i8) as i32) {
            {
                let mut __tmp_334 = {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        {
                            __two_digits_240(__v.as_pointer(), (absolute % 100) as i64)
                        };
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                };
                field!(this, out)
                    .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_334).chars()));
            };
        }
    }
    pub fn week(this: LvalueRef<Self>, mut letter: i8) {
        let this = this.as_pointer();
        object!(date,  std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  , |date| { temporary!(__tmp_335: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(date.clone(), LvalueRef::bind(temporary!(__tmp_335, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(__tmp_335.as_pointer(), LvalueRef::bind(field_ptr!(field_ptr!(this , fields) , days) )) ) ))  });
        object!(first, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_1());
        if (letter as i32) == (('V' as i8) as i32) {
            {
                temporary!(__tmp_337: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_339: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_338: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_336: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_336 = Rc::new(RefCell::new({
                            temporary!(
                                __tmp_337 = Rc::new(RefCell::new({
                                    operator_sub_202(
                                        LvalueRef::bind(Thursday_232.with(|v| v.as_pointer())),
                                        LvalueRef::bind(Monday_231.with(|v| v.as_pointer())),
                                    )
                                }))
                            );
                            temporary!(
                                __tmp_338 = Rc::new(RefCell::new({
                                    temporary!(
                                        __tmp_339,
                                        std_chrono_weekday::constructor_3(
                                            __tmp_339.as_pointer(),
                                            LvalueRef::bind(date.as_pointer())
                                        )
                                    );
                                    operator_sub_202(
                                        LvalueRef::bind(__tmp_339.as_pointer()),
                                        LvalueRef::bind(Monday_231.with(|v| v.as_pointer())),
                                    )
                                }))
                            );
                            operator_sub_93(
                                LvalueRef::bind(__tmp_337.as_pointer()),
                                LvalueRef::bind(__tmp_338.as_pointer()),
                            )
                        }))
                    );
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ :: operator_add_assign ( LvalueRef::bind(date .as_pointer() ) , LvalueRef ::bind ( __tmp_336.as_pointer() ) , )
                }
            };
            {
                temporary!(__tmp_343: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_342: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_341: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_340: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = {
                    std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_340 = Rc::new(RefCell::new(  { temporary!(__tmp_341 = Rc::new(RefCell::new(  { temporary!(__tmp_342 = Rc::new(RefCell::new(  { std_chrono_year_month_day::year ( LvalueRef::bind(temporary!(__tmp_343, std_chrono_year_month_day::constructor_3(__tmp_343.as_pointer(), LvalueRef::bind(date .as_pointer() )) )) , ) }   ))); operator_div_219 ( LvalueRef ::bind ( __tmp_342.as_pointer() ) , LvalueRef ::bind ( January_229.with(|v| v.as_pointer()) ) , ) }   ))); operator_div_221 ( LvalueRef ::bind ( __tmp_341.as_pointer() ) , 1 , ) }   )))) , )
                };
                (*first.borrow_mut()) = __rhs
            };
        } else {
            let start: Value<std_chrono_weekday> =
                Rc::new(RefCell::new(if (letter as i32) == (('U' as i8) as i32) {
                    Sunday_230.with(|rc| *rc.borrow())
                } else {
                    Monday_231.with(|rc| *rc.borrow())
                }));
            {
                temporary!(__tmp_346: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_345: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_347: Value<std_chrono_weekday_indexed > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_344: Value<std_chrono_year_month_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = {
                    std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_344 = Rc::new(RefCell::new(  { temporary!(__tmp_345 = Rc::new(RefCell::new(  { temporary!(__tmp_346, std_chrono_year::constructor_2(__tmp_346.as_pointer(), field!(field!(this , fields), year).read() ) ); operator_div_219 ( LvalueRef ::bind ( __tmp_346.as_pointer() ) , LvalueRef ::bind ( January_229.with(|v| v.as_pointer()) ) , ) }   ))); temporary!(__tmp_347 = Rc::new(RefCell::new(  { std_chrono_weekday :: operator_index_15 ( LvalueRef::bind(start .as_pointer() ) , 1_u32 , ) }   ))); operator_div_222 ( LvalueRef ::bind ( __tmp_345.as_pointer() ) , LvalueRef ::bind ( __tmp_347.as_pointer() ) , ) }   )))) , )
                };
                (*first.borrow_mut()) = __rhs
            };
        }
        let mut n: i64 = {
            temporary!(__tmp_348: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(temporary!(
                    __tmp_348 = Rc::new(RefCell::new({
                        operator_sub_120(
                            LvalueRef::bind(date.as_pointer()),
                            LvalueRef::bind(first.as_pointer()),
                        )
                    }))
                )))
            }
        };
        {
            let mut __tmp_349 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        __two_digits_240(
                            __v.as_pointer(),
                            if n < 0_i64 {
                                0_i64
                            } else {
                                (n / 7_i64) + 1_i64
                            },
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_349).chars()));
        };
    }
    pub fn zone_offset(this: LvalueRef<Self>, mut with_colon: bool) {
        let this = this.as_pointer();
        if !(field!(field!(this, fields), has_offset).read()) {
            {
                std___format___chrono_writer::no_time_zone()
            };
        }
        let mut offset: i64 = if field!(field!(this, fields), offset).read() < 0_i64 {
            -field!(field!(this, fields), offset).read()
        } else {
            field!(field!(this, fields), offset).read()
        };
        {
            let mut __tmp_350 = {
                if field!(field!(this, fields), offset).read() < 0_i64 {
                    '-' as i8
                } else {
                    '+' as i8
                }
            };
            field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[__tmp_350]));
        };
        {
            let mut __tmp_351 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        __two_digits_240(__v.as_pointer(), offset / 3600_i64)
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_351).chars()));
        };
        if with_colon {
            {
                field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[':' as i8]));
            };
        }
        {
            let mut __tmp_352 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        __two_digits_240(__v.as_pointer(), (offset / 60_i64) % 60_i64)
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_352).chars()));
        };
    }
    pub fn no_time_zone() {
        {
            __throw_format_error_166(Ptr::<i8>::from_string_literal(
                b"format error: no timezone available for %Z or %z",
            ))
        };
    }
    pub fn convert(this: LvalueRef<Self>, mut letter: i8, mut modifier: i8) {
        let this = this.as_pointer();
        'switch: {
            match { letter as i32 } {
                __v if __v == (('a' as i8) as i32) => {
                    {
                        temporary!(__tmp_354: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_353: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_353 = Rc::new(RefCell::new({
                                    std_basic_string_view_char__std_char_traits_char__::substr ( LvalueRef::bind(temporary!(__tmp_354, std_basic_string_view_char__std_char_traits_char__::constructor_4(__tmp_354.as_pointer(),   { __weekday_name_245 ( field!(field!(this , fields), weekday).read() , ) }   ) )) , 0_usize , 3_usize , )
                                }))
                            );
                            basic_string_operator_PlusEqual_247(
                                LvalueRef::bind(field_ref!(this, out).as_pointer()),
                                LvalueRef::bind(__tmp_353.as_pointer()),
                            )
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('A' as i8) as i32) => {
                    {
                        let mut __tmp_355 = {
                            { __weekday_name_245(field!(field!(this, fields), weekday).read()) }
                        };
                        let __s = (__tmp_355).to_c_bytes();
                        field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
                    };
                    break 'switch;
                }
                __v if __v == (('b' as i8) as i32) || __v == (('h' as i8) as i32) => {
                    {
                        temporary!(__tmp_357: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_356: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_356 = Rc::new(RefCell::new({
                                    std_basic_string_view_char__std_char_traits_char__::substr ( LvalueRef::bind(temporary!(__tmp_357, std_basic_string_view_char__std_char_traits_char__::constructor_4(__tmp_357.as_pointer(),   { __month_name_246 ( field!(field!(this , fields), month).read() , ) }   ) )) , 0_usize , 3_usize , )
                                }))
                            );
                            basic_string_operator_PlusEqual_247(
                                LvalueRef::bind(field_ref!(this, out).as_pointer()),
                                LvalueRef::bind(__tmp_356.as_pointer()),
                            )
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('B' as i8) as i32) => {
                    {
                        let mut __tmp_358 =
                            { { __month_name_246(field!(field!(this, fields), month).read()) } };
                        let __s = (__tmp_358).to_c_bytes();
                        field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
                    };
                    break 'switch;
                }
                __v if __v == (('c' as i8) as i32) => {
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'a' as i8,
                            0_i8,
                        )
                    };
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[' ' as i8]));
                    };
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'b' as i8,
                            0_i8,
                        )
                    };
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[' ' as i8]));
                    };
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'e' as i8,
                            0_i8,
                        )
                    };
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[' ' as i8]));
                    };
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'X' as i8,
                            0_i8,
                        )
                    };
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[' ' as i8]));
                    };
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'Y' as i8,
                            0_i8,
                        )
                    };
                    break 'switch;
                }
                __v if __v == (('C' as i8) as i32)
                    || __v == (('y' as i8) as i32)
                    || __v == (('Y' as i8) as i32) =>
                {
                    {
                        std___format___chrono_writer::year(
                            LvalueRef::bind(this.clone()),
                            field!(field!(this, fields), year).read(),
                            letter,
                        )
                    };
                    break 'switch;
                }
                __v if __v == (('d' as i8) as i32) => {
                    {
                        let mut __tmp_359 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    __two_digits_240(
                                        __v.as_pointer(),
                                        field!(field!(this, fields), day).read() as i64,
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_359).chars()));
                    };
                    break 'switch;
                }
                __v if __v == (('e' as i8) as i32) => {
                    {
                        let mut __tmp_360 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    __two_digits_240(
                                        __v.as_pointer(),
                                        field!(field!(this, fields), day).read() as i64,
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_360).chars()));
                    };
                    if field!(field!(this, fields), day).read() < 10_u32 {
                        vec_elem!(this, out, {
                            (((*this.upgrade().deref()).out).len() - 1).wrapping_sub(2_usize)
                        })
                        .write(' ' as i8);
                    }
                    break 'switch;
                }
                __v if __v == (('D' as i8) as i32) || __v == (('x' as i8) as i32) => {
                    {
                        let mut __tmp_361 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    __two_digits_240(
                                        __v.as_pointer(),
                                        field!(field!(this, fields), month).read() as i64,
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_361).chars()));
                    };
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&['/' as i8]));
                    };
                    {
                        let mut __tmp_362 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    __two_digits_240(
                                        __v.as_pointer(),
                                        field!(field!(this, fields), day).read() as i64,
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_362).chars()));
                    };
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&['/' as i8]));
                    };
                    {
                        std___format___chrono_writer::year(
                            LvalueRef::bind(this.clone()),
                            field!(field!(this, fields), year).read(),
                            'y' as i8,
                        )
                    };
                    break 'switch;
                }
                __v if __v == (('F' as i8) as i32) => {
                    {
                        let mut __tmp_363 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    format_196(
                                        __v.as_pointer(),
                                        {
                                            let __v: Value<std_basic_format_string_char__int_ref_> =
                                                Rc::new(RefCell::new(
                                                    ZeroInitialization::zero_init(),
                                                ));
                                            std_basic_format_string_char__int_ref_::constructor_1_1(
                                                __v.as_pointer(),
                                                Ptr::<i8>::from_string_literal(b"{:04}-"),
                                            );
                                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                        },
                                        LvalueRef::bind(field_ptr!(field_ptr!(this, fields), year)),
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_363).chars()));
                    };
                    {
                        let mut __tmp_364 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    __two_digits_240(
                                        __v.as_pointer(),
                                        field!(field!(this, fields), month).read() as i64,
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_364).chars()));
                    };
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&['-' as i8]));
                    };
                    {
                        let mut __tmp_365 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    __two_digits_240(
                                        __v.as_pointer(),
                                        field!(field!(this, fields), day).read() as i64,
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_365).chars()));
                    };
                    break 'switch;
                }
                __v if __v == (('g' as i8) as i32) || __v == (('G' as i8) as i32) => {
                    object!(date,  std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  , |date| { temporary!(__tmp_366: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(date.clone(), LvalueRef::bind(temporary!(__tmp_366, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(__tmp_366.as_pointer(), LvalueRef::bind(field_ptr!(field_ptr!(this , fields) , days) )) ) ))  });
                    let thursday : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_369: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_368: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_367: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_371: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_370: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_367 = Rc::new(RefCell::new(  { temporary!(__tmp_368, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(__tmp_368.as_pointer(), LvalueRef::bind(temporary!(__tmp_369 = Rc::new(RefCell::new(3 ))) )) ); operator_add_116 ( LvalueRef ::bind ( date .as_pointer() ) , LvalueRef ::bind ( __tmp_368.as_pointer() ) , ) }   ))); temporary!(__tmp_370 = Rc::new(RefCell::new(    { temporary!(__tmp_371, std_chrono_weekday::constructor_3(__tmp_371.as_pointer(), LvalueRef::bind(date .as_pointer() )) ); operator_sub_202 ( LvalueRef ::bind ( __tmp_371.as_pointer() ) , LvalueRef ::bind ( Monday_231.with(|v| v.as_pointer()) ) , ) }     ))); operator_sub_119 ( LvalueRef ::bind ( __tmp_367.as_pointer() ) , LvalueRef ::bind ( __tmp_370.as_pointer() ) , ) }   } )) ;
                    {
                        temporary!(__tmp_373: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_372: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            std___format___chrono_writer::year(
                                LvalueRef::bind(this.clone()),
                                {
                                    std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                                        __tmp_372 = Rc::new(RefCell::new({
                                            std_chrono_year_month_day::year(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_373,
                                                    std_chrono_year_month_day::constructor_3(
                                                        __tmp_373.as_pointer(),
                                                        LvalueRef::bind(thursday.as_pointer())
                                                    )
                                                ),
                                            ))
                                        }))
                                    )))
                                },
                                if (letter as i32) == (('g' as i8) as i32) {
                                    'y' as i8
                                } else {
                                    'Y' as i8
                                },
                            )
                        }
                    };
                    break 'switch;
                }
                __v if __v == (('H' as i8) as i32) => {
                    {
                        std___format___chrono_writer::sign(LvalueRef::bind(this.clone()))
                    };
                    {
                        let mut __tmp_374 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    __two_digits_240(
                                        __v.as_pointer(),
                                        field!(field!(this, fields), hours).read(),
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_374).chars()));
                    };
                    break 'switch;
                }
                __v if __v == (('I' as i8) as i32) => {
                    {
                        std___format___chrono_writer::sign(LvalueRef::bind(this.clone()))
                    };
                    {
                        let mut __tmp_375 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    __two_digits_240(
                                        __v.as_pointer(),
                                        if field!(field!(this, fields), hours).read() == 0_i64 {
                                            12_i64
                                        } else {
                                            if field!(field!(this, fields), hours).read() > 12_i64 {
                                                field!(field!(this, fields), hours).read() - 12_i64
                                            } else {
                                                field!(field!(this, fields), hours).read()
                                            }
                                        },
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_375).chars()));
                    };
                    break 'switch;
                }
                __v if __v == (('j' as i8) as i32) => {
                    {
                        std___format___chrono_writer::sign(LvalueRef::bind(this.clone()))
                    };
                    if (field!(field!(this, fields), parts).read() & (128 as i32)) != 0 {
                        {
                            let mut __tmp_376 = {
                                i64::format_into(
                                    field!(field!(this, fields), days).read(),
                                    &mut std::fmt::NumBuffer::new(),
                                )
                                .bytes()
                                .map(|__b| __b as i8)
                                .chain([0])
                                .collect::<Vec<_>>()
                            };
                            field!(this, out).with_mut(|__v: &mut Vec<i8>| {
                                __v.append_chars((__tmp_376).chars())
                            });
                        };
                    } else {
                        let first : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_379: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_378: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_377: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_377 = Rc::new(RefCell::new(  { temporary!(__tmp_378 = Rc::new(RefCell::new(  { temporary!(__tmp_379, std_chrono_year::constructor_2(__tmp_379.as_pointer(), field!(field!(this , fields), year).read() ) ); operator_div_219 ( LvalueRef ::bind ( __tmp_379.as_pointer() ) , LvalueRef ::bind ( January_229.with(|v| v.as_pointer()) ) , ) }   ))); operator_div_221 ( LvalueRef ::bind ( __tmp_378.as_pointer() ) , 1 , ) }   )))) , ) }   } )) ;
                        {
                            temporary!(__tmp_382: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            temporary!(__tmp_381: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                let mut __tmp_380 = {
                                    {
                                        let __v: Value<Vec<i8>> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            temporary!(
                                                __tmp_381 = Rc::new(RefCell::new(
                                                    (field!(field!(this, fields), days).read()
                                                        + 1_i64)
                                                        - ({
                                                            std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_382 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(first .as_pointer() ) , ) }   )))) , )
                                                        })
                                                ))
                                            );
                                            format_197(
                                                __v.as_pointer(),
                                                {
                                                    let __v: Value<
                                                        std_basic_format_string_char__long_,
                                                    > = Rc::new(RefCell::new(
                                                        ZeroInitialization::zero_init(),
                                                    ));
                                                    std_basic_format_string_char__long_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{:03}" ) ) ;
                                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                                },
                                                RvalueRef::bind(__tmp_381.as_pointer()),
                                            )
                                        };
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }
                                };
                                field!(this, out).with_mut(|__v: &mut Vec<i8>| {
                                    __v.append_chars((__tmp_380).chars())
                                });
                            }
                        };
                    }
                    break 'switch;
                }
                __v if __v == (('m' as i8) as i32) => {
                    {
                        let mut __tmp_383 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    __two_digits_240(
                                        __v.as_pointer(),
                                        field!(field!(this, fields), month).read() as i64,
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_383).chars()));
                    };
                    break 'switch;
                }
                __v if __v == (('M' as i8) as i32) => {
                    {
                        std___format___chrono_writer::sign(LvalueRef::bind(this.clone()))
                    };
                    {
                        let mut __tmp_384 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    __two_digits_240(
                                        __v.as_pointer(),
                                        field!(field!(this, fields), minutes).read(),
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_384).chars()));
                    };
                    break 'switch;
                }
                __v if __v == (('n' as i8) as i32) => {
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&['\n' as i8]));
                    };
                    break 'switch;
                }
                __v if __v == (('p' as i8) as i32) => {
                    {
                        let mut __tmp_385 = {
                            if field!(field!(this, fields), hours).read() >= 12_i64 {
                                Ptr::<i8>::from_string_literal(b"PM")
                            } else {
                                Ptr::<i8>::from_string_literal(b"AM")
                            }
                        };
                        let __s = (__tmp_385).to_c_bytes();
                        field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
                    };
                    break 'switch;
                }
                __v if __v == (('q' as i8) as i32) => {
                    {
                        let mut __tmp_386 = { field!(field!(this, fields), unit).cloned() };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_386).chars()));
                    };
                    break 'switch;
                }
                __v if __v == (('Q' as i8) as i32) => {
                    {
                        std___format___chrono_writer::sign(LvalueRef::bind(this.clone()))
                    };
                    {
                        let mut __tmp_387 = { field!(field!(this, fields), count).cloned() };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_387).chars()));
                    };
                    break 'switch;
                }
                __v if __v == (('r' as i8) as i32) => {
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'I' as i8,
                            0_i8,
                        )
                    };
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[':' as i8]));
                    };
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'M' as i8,
                            0_i8,
                        )
                    };
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[':' as i8]));
                    };
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'S' as i8,
                            'O' as i8,
                        )
                    };
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[' ' as i8]));
                    };
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'p' as i8,
                            0_i8,
                        )
                    };
                    break 'switch;
                }
                __v if __v == (('R' as i8) as i32) => {
                    {
                        std___format___chrono_writer::sign(LvalueRef::bind(this.clone()))
                    };
                    {
                        let mut __tmp_388 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    format_195(
                                        __v.as_pointer(),
                                        {
                                            let __v: Value<
                                                std_basic_format_string_char__long_ref_,
                                            > = Rc::new(RefCell::new(
                                                ZeroInitialization::zero_init(),
                                            ));
                                            std_basic_format_string_char__long_ref_::constructor_1_2(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{:02}:" ) ) ;
                                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                        },
                                        LvalueRef::bind(field_ptr!(
                                            field_ptr!(this, fields),
                                            hours
                                        )),
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_388).chars()));
                    };
                    {
                        let mut __tmp_389 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    __two_digits_240(
                                        __v.as_pointer(),
                                        field!(field!(this, fields), minutes).read(),
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_389).chars()));
                    };
                    break 'switch;
                }
                __v if __v == (('S' as i8) as i32) => {
                    {
                        std___format___chrono_writer::sign(LvalueRef::bind(this.clone()))
                    };
                    {
                        let mut __tmp_390 = {
                            if modifier != 0 {
                                {
                                    let __v: Value<Vec<i8>> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    {
                                        __two_digits_240(
                                            __v.as_pointer(),
                                            field!(field!(this, fields), seconds).read(),
                                        )
                                    };
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }
                            } else {
                                ((*this.upgrade().deref()).fields.precise_seconds).clone()
                            }
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_390).chars()));
                    };
                    break 'switch;
                }
                __v if __v == (('t' as i8) as i32) => {
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&['\t' as i8]));
                    };
                    break 'switch;
                }
                __v if __v == (('T' as i8) as i32) => {
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'R' as i8,
                            0_i8,
                        )
                    };
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[':' as i8]));
                    };
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'S' as i8,
                            0_i8,
                        )
                    };
                    break 'switch;
                }
                __v if __v == (('u' as i8) as i32) => {
                    {
                        let mut __tmp_391 = {
                            ((('0' as i8) as u32).wrapping_add(
                                if field!(field!(this, fields), weekday).read() != 0 {
                                    field!(field!(this, fields), weekday).read()
                                } else {
                                    7_u32
                                },
                            )) as i8
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[__tmp_391]));
                    };
                    break 'switch;
                }
                __v if __v == (('U' as i8) as i32)
                    || __v == (('V' as i8) as i32)
                    || __v == (('W' as i8) as i32) =>
                {
                    {
                        std___format___chrono_writer::week(LvalueRef::bind(this.clone()), letter)
                    };
                    break 'switch;
                }
                __v if __v == (('w' as i8) as i32) => {
                    {
                        let mut __tmp_392 = {
                            ((('0' as i8) as u32)
                                .wrapping_add(field!(field!(this, fields), weekday).read()))
                                as i8
                        };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[__tmp_392]));
                    };
                    break 'switch;
                }
                __v if __v == (('X' as i8) as i32) => {
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'R' as i8,
                            0_i8,
                        )
                    };
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[':' as i8]));
                    };
                    {
                        std___format___chrono_writer::convert(
                            LvalueRef::bind(this.clone()),
                            'S' as i8,
                            'O' as i8,
                        )
                    };
                    break 'switch;
                }
                __v if __v == (('z' as i8) as i32) => {
                    {
                        std___format___chrono_writer::zone_offset(
                            LvalueRef::bind(this.clone()),
                            (modifier as i32) != 0,
                        )
                    };
                    break 'switch;
                }
                __v if __v == (('Z' as i8) as i32) => {
                    if !(field!(field!(this, fields), has_abbreviation).read()) {
                        {
                            std___format___chrono_writer::no_time_zone()
                        };
                    }
                    {
                        let mut __tmp_393 = { field!(field!(this, fields), abbreviation).cloned() };
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_393).chars()));
                    };
                    break 'switch;
                }
                __v if __v == (('%' as i8) as i32) => {
                    {
                        field!(this, out)
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&['%' as i8]));
                    };
                    break 'switch;
                }
                _ => {}
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___format___chrono_writer>) {
        let _a0 = _a0.as_pointer();
        std___format___chrono_fields::constructor_3(
            field_ptr!(this, fields),
            RvalueRef::bind(field_ptr!(_a0, fields)),
        );
        field!(this, out).write(field!(_a0, out).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___format___chrono_fields::constructor_1(field_ptr!(this, fields));
        field!(this, out).write(vec![0]);
    }
}
pub fn __write_chrono_248(
    __return: Ptr<Vec<i8>>,
    fields: LvalueRef<Const<std___format___chrono_fields>>,
    spec: std_basic_string_view_char__std_char_traits_char__,
) {
    let fields = fields.const_cast();
    let spec: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(spec));
    let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_text = DestroyGuard::new(&text);
    object!(writer, std___format___chrono_writer::constructor_1());
    assign!(*field_ptr!(writer.as_pointer(), fields) = fields);
    {
        let mut i: usize = 0_usize;
        'loop_: while i
            < ({
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    spec.as_pointer(),
                ))
            })
        {
            'for_body: {
                if ((({
                    std_basic_string_view_char__std_char_traits_char__::operator_index(
                        LvalueRef::bind(spec.as_pointer()),
                        i,
                    )
                })
                .const_cast()
                .read()) as i32)
                    != (('%' as i8) as i32)
                {
                    {
                        let mut __tmp_394 = {
                            ({
                                std_basic_string_view_char__std_char_traits_char__::operator_index(
                                    LvalueRef::bind(spec.as_pointer()),
                                    i,
                                )
                            })
                            .const_cast()
                            .read()
                        };
                        (*text.borrow_mut()).append_chars(&[__tmp_394]);
                    };
                    break 'for_body;
                }
                i.prefix_inc();
                let mut modifier: i8 = 0_i8;
                if (i
                    < ({
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            spec.as_pointer(),
                        ))
                    }))
                    && ((((({
                        std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(spec.as_pointer()),
                            i,
                        )
                    })
                    .const_cast()
                    .read()) as i32)
                        == (('E' as i8) as i32))
                        || (((({
                            std_basic_string_view_char__std_char_traits_char__::operator_index(
                                LvalueRef::bind(spec.as_pointer()),
                                i,
                            )
                        })
                        .const_cast()
                        .read()) as i32)
                            == (('O' as i8) as i32)))
                {
                    modifier = (({
                        std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(spec.as_pointer()),
                            i,
                        )
                    })
                    .const_cast()
                    .read()) as i8;
                    i.prefix_inc();
                }
                let mut letter: i8 = (({
                    std_basic_string_view_char__std_char_traits_char__::operator_index(
                        LvalueRef::bind(spec.as_pointer()),
                        i,
                    )
                })
                .const_cast()
                .read()) as i8;
                {
                    std___format___chrono_writer::convert(
                        LvalueRef::bind(writer.as_pointer()),
                        letter,
                        modifier,
                    )
                };
                {
                    temporary!(__tmp_395: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_396: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_395 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                field_ref!(writer.as_pointer(), out).decay()
                            )))
                        );
                        temporary!(
                            __tmp_396 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (field_ref!(writer.as_pointer(), out).decay()).to_last()
                            )))
                        );
                        basic_string_append_249(
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_395.as_pointer()),
                            ParameterObject::bind(__tmp_396.as_pointer()),
                        )
                    }
                };
                {
                    ((*writer.borrow_mut()).out).clear();
                    ((*writer.borrow_mut()).out).push(0)
                };
            }
            i.prefix_inc();
        }
    }
    __return.write((*text.borrow_mut()).take_chars());
    return;
}
pub fn __write_chrono_250(
    __return: Ptr<Vec<i8>>,
    fields: LvalueRef<Const<std___format___chrono_fields>>,
    mut spec: Ptr<i8>,
) {
    let fields = fields.const_cast();
    {
        __write_chrono_248(__return.clone(), LvalueRef::bind((fields).clone()), {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                __v.as_pointer(),
                (spec).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    };
    return;
}
pub fn __time_point_fields_251(
    __return: Ptr<std___format___chrono_fields>,
    time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) {
    let time = time.const_cast();
    let fields: Ptr<std___format___chrono_fields> = __return.clone();
    std___format___chrono_fields::constructor_1(__return.clone());
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    let date: Value<std_chrono_duration_long__std_ratio_86400__1__> =
        Rc::new(RefCell::new({ floor_108(LvalueRef::bind((time).clone())) }));
    {
        temporary!(__tmp_397: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_397, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__tmp_397.as_pointer(), LvalueRef::bind(date .as_pointer() )) );
            __set_date_241(
                LvalueRef::bind((fields).clone()),
                LvalueRef::bind(__tmp_397.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_398: Value<std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_398,
                std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1___::constructor_2(
                    __tmp_398.as_pointer(),
                    {
                        operator_sub_97(
                            LvalueRef::bind((time).clone()),
                            LvalueRef::bind(date.as_pointer()),
                        )
                    }
                )
            );
            __set_time_242(
                LvalueRef::bind((fields).clone()),
                LvalueRef::bind(__tmp_398.as_pointer()),
            )
        }
    };
    field!(fields, parts).write(31 as i32);
    _returned_fields.release();
    return;
}
pub fn __time_point_fields_252(
    __return: Ptr<std___format___chrono_fields>,
    time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) {
    let time = time.const_cast();
    let fields: Ptr<std___format___chrono_fields> = __return.clone();
    std___format___chrono_fields::constructor_1(__return.clone());
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    let date: Value<std_chrono_duration_long__std_ratio_86400__1__> =
        Rc::new(RefCell::new({ floor_109(LvalueRef::bind((time).clone())) }));
    {
        temporary!(__tmp_399: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_399, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__tmp_399.as_pointer(), LvalueRef::bind(date .as_pointer() )) );
            __set_date_241(
                LvalueRef::bind((fields).clone()),
                LvalueRef::bind(__tmp_399.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_400: Value<std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_400,
                std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::constructor_2(
                    __tmp_400.as_pointer(),
                    {
                        operator_sub_98(
                            LvalueRef::bind((time).clone()),
                            LvalueRef::bind(date.as_pointer()),
                        )
                    }
                )
            );
            __set_time_243(
                LvalueRef::bind((fields).clone()),
                LvalueRef::bind(__tmp_400.as_pointer()),
            )
        }
    };
    field!(fields, parts).write(31 as i32);
    _returned_fields.release();
    return;
}
pub fn __fields_253(
    __return: Ptr<std___format___chrono_fields>,
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) {
    let time = time.const_cast();
    let fields: Ptr<std___format___chrono_fields> = __return.clone();
    {
        temporary!(__tmp_401: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_401 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((time ).clone()) , )
                }))
            );
            __time_point_fields_251(__return.clone(), LvalueRef::bind(__tmp_401.as_pointer()))
        }
    };
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    field!(fields, parts).write(63 as i32);
    field!(fields, has_abbreviation).write(true);
    {
        let __s = (Ptr::<i8>::from_string_literal(b"UTC")).to_c_bytes();
        field!(fields, abbreviation)
            .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
    field!(fields, has_offset).write(true);
    _returned_fields.release();
    return;
}
pub fn __fields_254(
    __return: Ptr<std___format___chrono_fields>,
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >>,
) {
    let time = time.const_cast();
    let fields: Ptr<std___format___chrono_fields> = __return.clone();
    {
        temporary!(__tmp_402: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_402 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___::time_since_epoch ( LvalueRef::bind((time ).clone()) , )
                }))
            );
            __time_point_fields_252(__return.clone(), LvalueRef::bind(__tmp_402.as_pointer()))
        }
    };
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    field!(fields, parts).write(63 as i32);
    field!(fields, has_abbreviation).write(true);
    {
        let __s = (Ptr::<i8>::from_string_literal(b"UTC")).to_c_bytes();
        field!(fields, abbreviation)
            .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
    field!(fields, has_offset).write(true);
    _returned_fields.release();
    return;
}
pub fn __fields_255(
    __return: Ptr<std___format___chrono_fields>,
    time: LvalueRef<
        Const<
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
        >,
    >,
) {
    let time = time.const_cast();
    {
        temporary!(__tmp_403: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_403 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((time ).clone()) , )
                }))
            );
            __time_point_fields_251(__return.clone(), LvalueRef::bind(__tmp_403.as_pointer()))
        }
    };
    return;
}
pub fn __fields_256(
    __return: Ptr<std___format___chrono_fields>,
    d: LvalueRef<Const<std_chrono_day>>,
) {
    let d = d.const_cast();
    let fields: Ptr<std___format___chrono_fields> = __return.clone();
    std___format___chrono_fields::constructor_1(__return.clone());
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    field!(fields, parts).write(4 as i32);
    let __rhs = { std_chrono_day::to_u32(LvalueRef::bind((d).clone())) };
    field!(fields, day).write(__rhs);
    _returned_fields.release();
    return;
}
pub fn __fields_257(
    __return: Ptr<std___format___chrono_fields>,
    m: LvalueRef<Const<std_chrono_month>>,
) {
    let m = m.const_cast();
    let fields: Ptr<std___format___chrono_fields> = __return.clone();
    std___format___chrono_fields::constructor_1(__return.clone());
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    field!(fields, parts).write(2 as i32);
    let __rhs = { std_chrono_month::to_u32(LvalueRef::bind((m).clone())) };
    field!(fields, month).write(__rhs);
    _returned_fields.release();
    return;
}
pub fn __fields_258(
    __return: Ptr<std___format___chrono_fields>,
    day: LvalueRef<Const<std_chrono_weekday>>,
) {
    let day = day.const_cast();
    let fields: Ptr<std___format___chrono_fields> = __return.clone();
    std___format___chrono_fields::constructor_1(__return.clone());
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    field!(fields, parts).write(8 as i32);
    let __rhs = { std_chrono_weekday::c_encoding(LvalueRef::bind((day).clone())) };
    field!(fields, weekday).write(__rhs);
    _returned_fields.release();
    return;
}
pub fn __fields_259(
    __return: Ptr<std___format___chrono_fields>,
    date: LvalueRef<Const<std_chrono_year_month_day>>,
) {
    let date = date.const_cast();
    let fields: Ptr<std___format___chrono_fields> = __return.clone();
    std___format___chrono_fields::constructor_1(__return.clone());
    let _returned_fields = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    {
        temporary!(__tmp_404: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_404 = Rc::new(RefCell::new({
                    std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind((date ).clone()) , )
                }))
            );
            __set_date_241(
                LvalueRef::bind((fields).clone()),
                LvalueRef::bind(__tmp_404.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_405: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                __tmp_405 = Rc::new(RefCell::new({
                    std_chrono_year_month_day::year(LvalueRef::bind((date).clone()))
                }))
            )))
        };
        field!(fields, year).write(__rhs)
    };
    {
        temporary!(__tmp_406: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_month::to_u32(LvalueRef::bind(temporary!(
                __tmp_406 = Rc::new(RefCell::new({
                    std_chrono_year_month_day::month(LvalueRef::bind((date).clone()))
                }))
            )))
        };
        field!(fields, month).write(__rhs)
    };
    {
        temporary!(__tmp_407: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            std_chrono_day::to_u32(LvalueRef::bind(temporary!(
                __tmp_407 = Rc::new(RefCell::new({
                    std_chrono_year_month_day::day(LvalueRef::bind((date).clone()))
                }))
            )))
        };
        field!(fields, day).write(__rhs)
    };
    field!(fields, parts).write(15 as i32);
    _returned_fields.release();
    return;
}
pub fn __text_260(__return: Ptr<Vec<i8>>, d: LvalueRef<Const<std_chrono_day>>) {
    let d = d.const_cast();
    object!(text, Vec<i8>, |text| {
        temporary!(__tmp_408: Value<std___format___chrono_fields > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_408, {
                __fields_256(__tmp_408.as_pointer(), LvalueRef::bind((d).clone()))
            });
            __write_chrono_250(
                text.clone(),
                LvalueRef::bind(__tmp_408.as_pointer()),
                Ptr::<i8>::from_string_literal(b"%d"),
            )
        }
    });
    if !({ std_chrono_day::ok(LvalueRef::bind((d).clone())) }) {
        {
            temporary!(__tmp_410: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_409: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                (*text.borrow_mut()) = (temporary!(__tmp_409 = Rc::new(RefCell::new({let mut __tmp2 =  { let __v: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { temporary!(__tmp_410 = Rc::new(RefCell::new(  { std_chrono_day::to_u32 ( LvalueRef::bind((d ).clone()) , ) }   ))); format_198 ( __v.as_pointer() , { let __v: Value<std_basic_format_string_char__unsigned_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_format_string_char__unsigned_int_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{:02}" ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_410.as_pointer() ) , ) }   ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  ; __tmp2.pop(); (Ptr::<i8 >::from_string_literal(b" is not a valid day" ) ).with_c_str(|__s| __tmp2.extend_from_slice(__s)); __tmp2.push(0); __tmp2} ))) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ;
            }
        };
    }
    __return.write((*text.borrow_mut()).take_chars());
    return;
}
pub fn __text_261(__return: Ptr<Vec<i8>>, m: LvalueRef<Const<std_chrono_month>>) {
    let m = m.const_cast();
    {
        temporary!(__tmp_411: Value<std___format___chrono_fields > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if { std_chrono_month::ok(LvalueRef::bind((m).clone())) } {
            {
                temporary!(__tmp_411, {
                    __fields_257(__tmp_411.as_pointer(), LvalueRef::bind((m).clone()))
                });
                __write_chrono_250(
                    __return.clone(),
                    LvalueRef::bind(__tmp_411.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"%b"),
                )
            };
        } else {
            (__return.clone()).write({
                let mut __tmp2 = u32::format_into(
                    { std_chrono_month::to_u32(LvalueRef::bind((m).clone())) },
                    &mut std::fmt::NumBuffer::new(),
                )
                .bytes()
                .map(|__b| __b as i8)
                .chain([0])
                .collect::<Vec<_>>();
                __tmp2.pop();
                (Ptr::<i8>::from_string_literal(b" is not a valid month"))
                    .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                __tmp2.push(0);
                __tmp2
            });
        }
    };
    return;
}
pub fn __text_262(__return: Ptr<Vec<i8>>, y: LvalueRef<Const<std_chrono_year>>) {
    let y = y.const_cast();
    let mut n: i32 = { std_chrono_year::to_i32(LvalueRef::bind((y).clone())) };
    object!(text, Vec<i8>, |text| {
        temporary!(__tmp_412: Value<Ptr< i8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_413: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_412 = Rc::new(RefCell::new(if n < 0 {
                    Ptr::<i8>::from_string_literal(b"-")
                } else {
                    Ptr::<i8>::from_string_literal(b"")
                }))
            );
            temporary!(__tmp_413 = Rc::new(RefCell::new(if n < 0 { -n } else { n })));
            format_199(
                text.clone(),
                {
                    let __v: Value<std_basic_format_string_char__const_char_ptr__int_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__const_char_ptr__int_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{}{:04}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_412.as_pointer()),
                RvalueRef::bind(__tmp_413.as_pointer()),
            )
        }
    });
    __return.write(if { std_chrono_year::ok(LvalueRef::bind((y).clone())) } {
        (*text.borrow()).clone()
    } else {
        {
            let mut r = { (*text.borrow()).clone() };
            r.pop();
            (Ptr::<i8>::from_string_literal(b" is not a valid year"))
                .with_c_str(|__s| r.extend_from_slice(__s));
            r.push(0);
            r
        }
    });
    return;
}
pub fn __text_263(__return: Ptr<Vec<i8>>, day: LvalueRef<Const<std_chrono_weekday>>) {
    let day = day.const_cast();
    {
        temporary!(__tmp_414: Value<std___format___chrono_fields > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if { std_chrono_weekday::ok(LvalueRef::bind((day).clone())) } {
            {
                temporary!(__tmp_414, {
                    __fields_258(__tmp_414.as_pointer(), LvalueRef::bind((day).clone()))
                });
                __write_chrono_250(
                    __return.clone(),
                    LvalueRef::bind(__tmp_414.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"%a"),
                )
            };
        } else {
            (__return.clone()).write({
                let mut __tmp2 = u32::format_into(
                    { std_chrono_weekday::c_encoding(LvalueRef::bind((day).clone())) },
                    &mut std::fmt::NumBuffer::new(),
                )
                .bytes()
                .map(|__b| __b as i8)
                .chain([0])
                .collect::<Vec<_>>();
                __tmp2.pop();
                (Ptr::<i8>::from_string_literal(b" is not a valid weekday"))
                    .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                __tmp2.push(0);
                __tmp2
            });
        }
    };
    return;
}
pub fn __text_264(__return: Ptr<Vec<i8>>, date: LvalueRef<Const<std_chrono_month_day>>) {
    let date = date.const_cast();
    __return .write ( { temporary!(__tmp_415: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_417: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_416: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s =  {let mut __tmp2 =  { let __v: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { temporary!(__tmp_415 = Rc::new(RefCell::new(  { std_chrono_month_day::month ( LvalueRef::bind((date ).clone()) , ) }   ))); __text_261 ( __v.as_pointer() , LvalueRef ::bind ( __tmp_415.as_pointer() ) , ) }   ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  ; __tmp2.pop(); (Ptr::<i8 >::from_string_literal(b"/" ) ).with_c_str(|__s| __tmp2.extend_from_slice(__s)); __tmp2.push(0); __tmp2}  ; __s.append_chars(( *temporary!(__tmp_416,   { temporary!(__tmp_417 = Rc::new(RefCell::new(  { std_chrono_month_day::day ( LvalueRef::bind((date ).clone()) , ) }   ))); __text_260 ( __tmp_416.as_pointer() , LvalueRef ::bind ( __tmp_417.as_pointer() ) , ) }   ) .upgrade().deref()  ).chars()); __s} } ) ;
    return;
}
pub fn __text_265(__return: Ptr<Vec<i8>>, date: LvalueRef<Const<std_chrono_year_month>>) {
    let date = date.const_cast();
    __return .write ( { temporary!(__tmp_418: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_420: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_419: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s =  {let mut __tmp2 =  { let __v: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { temporary!(__tmp_418 = Rc::new(RefCell::new(  { std_chrono_year_month::year ( LvalueRef::bind((date ).clone()) , ) }   ))); __text_262 ( __v.as_pointer() , LvalueRef ::bind ( __tmp_418.as_pointer() ) , ) }   ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  ; __tmp2.pop(); (Ptr::<i8 >::from_string_literal(b"/" ) ).with_c_str(|__s| __tmp2.extend_from_slice(__s)); __tmp2.push(0); __tmp2}  ; __s.append_chars(( *temporary!(__tmp_419,   { temporary!(__tmp_420 = Rc::new(RefCell::new(  { std_chrono_year_month::month ( LvalueRef::bind((date ).clone()) , ) }   ))); __text_261 ( __tmp_419.as_pointer() , LvalueRef ::bind ( __tmp_420.as_pointer() ) , ) }   ) .upgrade().deref()  ).chars()); __s} } ) ;
    return;
}
pub fn __text_266(__return: Ptr<Vec<i8>>, date: LvalueRef<Const<std_chrono_year_month_day>>) {
    let date = date.const_cast();
    object!(text, Vec<i8>, |text| {
        temporary!(__tmp_421: Value<std___format___chrono_fields > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_421, {
                __fields_259(__tmp_421.as_pointer(), LvalueRef::bind((date).clone()))
            });
            __write_chrono_250(
                text.clone(),
                LvalueRef::bind(__tmp_421.as_pointer()),
                Ptr::<i8>::from_string_literal(b"%F"),
            )
        }
    });
    __return.write(
        if { std_chrono_year_month_day::ok(LvalueRef::bind((date).clone())) } {
            (*text.borrow()).clone()
        } else {
            {
                let mut r = { (*text.borrow()).clone() };
                r.pop();
                (Ptr::<i8>::from_string_literal(b" is not a valid date"))
                    .with_c_str(|__s| r.extend_from_slice(__s));
                r.push(0);
                r
            }
        },
    );
    return;
}
pub fn __text_267(
    __return: Ptr<Vec<i8>>,
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) {
    let time = time.const_cast();
    {
        {
            temporary!(__tmp_422: Value<std___format___chrono_fields > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_422, {
                    __fields_253(__tmp_422.as_pointer(), LvalueRef::bind((time).clone()))
                });
                __write_chrono_250(
                    __return.clone(),
                    LvalueRef::bind(__tmp_422.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"%F %T"),
                )
            }
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __text_268(
    __return: Ptr<Vec<i8>>,
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >>,
) {
    let time = time.const_cast();
    {
        {
            temporary!(__tmp_423: Value<std___format___chrono_fields > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_423, {
                    __fields_254(__tmp_423.as_pointer(), LvalueRef::bind((time).clone()))
                });
                __write_chrono_250(
                    __return.clone(),
                    LvalueRef::bind(__tmp_423.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"%F %T"),
                )
            }
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __text_269(
    __return: Ptr<Vec<i8>>,
    time: LvalueRef<
        Const<
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
        >,
    >,
) {
    let time = time.const_cast();
    {
        {
            temporary!(__tmp_424: Value<std___format___chrono_fields > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_424, {
                    __fields_255(__tmp_424.as_pointer(), LvalueRef::bind((time).clone()))
                });
                __write_chrono_250(
                    __return.clone(),
                    LvalueRef::bind(__tmp_424.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"%F %T"),
                )
            }
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __text_270(
    __return: Ptr<Vec<i8>>,
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
) {
    let time = time.const_cast();
    {
        {
            temporary!(__tmp_428: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_427: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_426: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_425: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_425, std_chrono_year_month_day::constructor_3(__tmp_425.as_pointer(), LvalueRef::bind(temporary!(__tmp_426, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__tmp_426.as_pointer(), LvalueRef::bind(temporary!(__tmp_427 = Rc::new(RefCell::new(  { temporary!(__tmp_428 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((time ).clone()) , ) }   ))); floor_110 ( LvalueRef ::bind ( __tmp_428.as_pointer() ) , ) }   ))) )) ) )) );
                __text_266(__return.clone(), LvalueRef::bind(__tmp_425.as_pointer()))
            }
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static __has_operator_271: Value<bool> =
        Rc::new(RefCell::new((false) || ((!(false)) && (true))));
);
thread_local!(
    pub static __has_operator_273: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __has_operator_274: Value<bool> =
        Rc::new(RefCell::new((false) || ((!(false)) && (true))));
);
thread_local!(
    pub static __has_operator_276: Value<bool> =
        Rc::new(RefCell::new((false) || ((!(false)) && (true))));
);
thread_local!(
    pub static __has_operator_277: Value<bool> =
        Rc::new(RefCell::new((true) || ((!(false)) && (false))));
);
thread_local!(
    pub static __has_operator_279: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __has_operator_280: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __has_operator_281: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __has_operator_282: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __has_operator_283: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __has_operator_284: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __has_operator_285: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __has_operator_286: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __has_operator_287: Value<bool> = Rc::new(RefCell::new(true));
);
pub fn operator_shl_288(
    out: LvalueRef<Stream>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let d = d.const_cast();
    let text: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
    let _dtor_text = DestroyGuard::new(&text);
    {
        let mut __tmp_429 = { (*out.upgrade().deref()).flags() };
        (*text.borrow_mut()).set_flags(__tmp_429, !0)
    };
    {
        let mut __tmp_430 = { (*out.upgrade().deref()).precision() };
        (*text.borrow_mut()).set_precision(__tmp_430)
    };
    match (
        {
            let mut __tmp_432 = {
                { std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind((d).clone())) }
            };
            (*text.borrow_mut()).put(__tmp_432);
            text.as_pointer()
        },
        {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    __unit_suffix_244(__v.as_pointer(), 60 as i64, 1 as i64)
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        },
    ) {
        (__tmp_431, mut __tmp_433) => {
            __tmp_431.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_433)));
        }
    };
    return LvalueRef::bind({
        let mut __tmp_434 = { bytes_to_string((*text.borrow()).contents().to_vec()) };
        out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_434)));
        (out).clone()
    });
}
pub fn operator_shl_289(
    out: LvalueRef<Stream>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let d = d.const_cast();
    let text: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
    let _dtor_text = DestroyGuard::new(&text);
    {
        let mut __tmp_435 = { (*out.upgrade().deref()).flags() };
        (*text.borrow_mut()).set_flags(__tmp_435, !0)
    };
    {
        let mut __tmp_436 = { (*out.upgrade().deref()).precision() };
        (*text.borrow_mut()).set_precision(__tmp_436)
    };
    match (
        {
            let mut __tmp_438 = {
                { std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind((d).clone())) }
            };
            (*text.borrow_mut()).put(__tmp_438);
            text.as_pointer()
        },
        {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    __unit_suffix_244(__v.as_pointer(), 1 as i64, 1 as i64)
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        },
    ) {
        (__tmp_437, mut __tmp_439) => {
            __tmp_437.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_439)));
        }
    };
    return LvalueRef::bind({
        let mut __tmp_440 = { bytes_to_string((*text.borrow()).contents().to_vec()) };
        out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_440)));
        (out).clone()
    });
}
pub fn operator_shl_290(
    out: LvalueRef<Stream>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let d = d.const_cast();
    let text: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
    let _dtor_text = DestroyGuard::new(&text);
    {
        let mut __tmp_441 = { (*out.upgrade().deref()).flags() };
        (*text.borrow_mut()).set_flags(__tmp_441, !0)
    };
    {
        let mut __tmp_442 = { (*out.upgrade().deref()).precision() };
        (*text.borrow_mut()).set_precision(__tmp_442)
    };
    match (
        {
            let mut __tmp_444 = {
                {
                    std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(
                        (d).clone(),
                    ))
                }
            };
            (*text.borrow_mut()).put(__tmp_444);
            text.as_pointer()
        },
        {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    __unit_suffix_244(__v.as_pointer(), 1 as i64, 1000 as i64)
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        },
    ) {
        (__tmp_443, mut __tmp_445) => {
            __tmp_443.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_445)));
        }
    };
    return LvalueRef::bind({
        let mut __tmp_446 = { bytes_to_string((*text.borrow()).contents().to_vec()) };
        out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_446)));
        (out).clone()
    });
}
pub fn operator_shl_291(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let value = value.const_cast();
    object!(text, Vec<i8>, |text| ({
        __text_267(text.clone(), LvalueRef::bind((value).clone()))
    }));
    return LvalueRef::bind({
        temporary!(__tmp_448: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_449: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_450: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_447 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_448 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                        );
                        temporary!(
                            __tmp_449 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (text.decay()).to_last()
                            )))
                        );
                        temporary!(__tmp_450 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_292(
                            __v.as_pointer(),
                            ParameterObject::bind(__tmp_448.as_pointer()),
                            ParameterObject::bind(__tmp_449.as_pointer()),
                            LvalueRef::bind(__tmp_450.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_447)));
            (out).clone()
        }
    });
}
pub fn operator_shl_293(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let value = value.const_cast();
    object!(text, Vec<i8>, |text| ({
        __text_268(text.clone(), LvalueRef::bind((value).clone()))
    }));
    return LvalueRef::bind({
        temporary!(__tmp_452: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_453: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_454: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_451 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_452 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                        );
                        temporary!(
                            __tmp_453 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (text.decay()).to_last()
                            )))
                        );
                        temporary!(__tmp_454 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_292(
                            __v.as_pointer(),
                            ParameterObject::bind(__tmp_452.as_pointer()),
                            ParameterObject::bind(__tmp_453.as_pointer()),
                            LvalueRef::bind(__tmp_454.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_451)));
            (out).clone()
        }
    });
}
pub fn operator_shl_294(
    out: LvalueRef<Stream>,
    value: LvalueRef<
        Const<
            std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
        >,
    >,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let value = value.const_cast();
    object!(text, Vec<i8>, |text| ({
        __text_269(text.clone(), LvalueRef::bind((value).clone()))
    }));
    return LvalueRef::bind({
        temporary!(__tmp_456: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_457: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_458: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_455 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_456 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                        );
                        temporary!(
                            __tmp_457 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (text.decay()).to_last()
                            )))
                        );
                        temporary!(__tmp_458 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_292(
                            __v.as_pointer(),
                            ParameterObject::bind(__tmp_456.as_pointer()),
                            ParameterObject::bind(__tmp_457.as_pointer()),
                            LvalueRef::bind(__tmp_458.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_455)));
            (out).clone()
        }
    });
}
pub fn operator_shl_295(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let value = value.const_cast();
    object!(text, Vec<i8>, |text| ({
        __text_270(text.clone(), LvalueRef::bind((value).clone()))
    }));
    return LvalueRef::bind({
        temporary!(__tmp_460: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_461: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_462: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_459 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_460 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                        );
                        temporary!(
                            __tmp_461 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (text.decay()).to_last()
                            )))
                        );
                        temporary!(__tmp_462 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_292(
                            __v.as_pointer(),
                            ParameterObject::bind(__tmp_460.as_pointer()),
                            ParameterObject::bind(__tmp_461.as_pointer()),
                            LvalueRef::bind(__tmp_462.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_459)));
            (out).clone()
        }
    });
}
pub fn operator_shl_296(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_year_month_day>>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let value = value.const_cast();
    object!(text, Vec<i8>, |text| ({
        __text_266(text.clone(), LvalueRef::bind((value).clone()))
    }));
    return LvalueRef::bind({
        temporary!(__tmp_464: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_465: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_466: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_463 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_464 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                        );
                        temporary!(
                            __tmp_465 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (text.decay()).to_last()
                            )))
                        );
                        temporary!(__tmp_466 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_292(
                            __v.as_pointer(),
                            ParameterObject::bind(__tmp_464.as_pointer()),
                            ParameterObject::bind(__tmp_465.as_pointer()),
                            LvalueRef::bind(__tmp_466.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_463)));
            (out).clone()
        }
    });
}
pub fn operator_shl_297(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_year_month>>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let value = value.const_cast();
    object!(text, Vec<i8>, |text| ({
        __text_265(text.clone(), LvalueRef::bind((value).clone()))
    }));
    return LvalueRef::bind({
        temporary!(__tmp_468: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_469: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_470: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_467 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_468 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                        );
                        temporary!(
                            __tmp_469 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (text.decay()).to_last()
                            )))
                        );
                        temporary!(__tmp_470 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_292(
                            __v.as_pointer(),
                            ParameterObject::bind(__tmp_468.as_pointer()),
                            ParameterObject::bind(__tmp_469.as_pointer()),
                            LvalueRef::bind(__tmp_470.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_467)));
            (out).clone()
        }
    });
}
pub fn operator_shl_298(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_month_day>>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let value = value.const_cast();
    object!(text, Vec<i8>, |text| ({
        __text_264(text.clone(), LvalueRef::bind((value).clone()))
    }));
    return LvalueRef::bind({
        temporary!(__tmp_472: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_473: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_474: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_471 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_472 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                        );
                        temporary!(
                            __tmp_473 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (text.decay()).to_last()
                            )))
                        );
                        temporary!(__tmp_474 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_292(
                            __v.as_pointer(),
                            ParameterObject::bind(__tmp_472.as_pointer()),
                            ParameterObject::bind(__tmp_473.as_pointer()),
                            LvalueRef::bind(__tmp_474.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_471)));
            (out).clone()
        }
    });
}
pub fn operator_shl_299(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_month>>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let value = value.const_cast();
    object!(text, Vec<i8>, |text| ({
        __text_261(text.clone(), LvalueRef::bind((value).clone()))
    }));
    return LvalueRef::bind({
        temporary!(__tmp_476: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_477: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_478: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_475 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_476 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                        );
                        temporary!(
                            __tmp_477 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (text.decay()).to_last()
                            )))
                        );
                        temporary!(__tmp_478 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_292(
                            __v.as_pointer(),
                            ParameterObject::bind(__tmp_476.as_pointer()),
                            ParameterObject::bind(__tmp_477.as_pointer()),
                            LvalueRef::bind(__tmp_478.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_475)));
            (out).clone()
        }
    });
}
pub fn operator_shl_300(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_weekday>>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let value = value.const_cast();
    object!(text, Vec<i8>, |text| ({
        __text_263(text.clone(), LvalueRef::bind((value).clone()))
    }));
    return LvalueRef::bind({
        temporary!(__tmp_480: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_481: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_482: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_479 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_480 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                        );
                        temporary!(
                            __tmp_481 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (text.decay()).to_last()
                            )))
                        );
                        temporary!(__tmp_482 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_292(
                            __v.as_pointer(),
                            ParameterObject::bind(__tmp_480.as_pointer()),
                            ParameterObject::bind(__tmp_481.as_pointer()),
                            LvalueRef::bind(__tmp_482.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_479)));
            (out).clone()
        }
    });
}
pub fn operator_shl_301(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_year>>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let value = value.const_cast();
    object!(text, Vec<i8>, |text| ({
        __text_262(text.clone(), LvalueRef::bind((value).clone()))
    }));
    return LvalueRef::bind({
        temporary!(__tmp_484: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_485: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_486: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_483 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_484 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                        );
                        temporary!(
                            __tmp_485 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (text.decay()).to_last()
                            )))
                        );
                        temporary!(__tmp_486 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_292(
                            __v.as_pointer(),
                            ParameterObject::bind(__tmp_484.as_pointer()),
                            ParameterObject::bind(__tmp_485.as_pointer()),
                            LvalueRef::bind(__tmp_486.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_483)));
            (out).clone()
        }
    });
}
pub fn operator_shl_302(
    out: LvalueRef<Stream>,
    value: LvalueRef<Const<std_chrono_day>>,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let value = value.const_cast();
    object!(text, Vec<i8>, |text| ({
        __text_260(text.clone(), LvalueRef::bind((value).clone()))
    }));
    return LvalueRef::bind({
        temporary!(__tmp_488: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_489: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_490: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_487 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_488 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                        );
                        temporary!(
                            __tmp_489 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (text.decay()).to_last()
                            )))
                        );
                        temporary!(__tmp_490 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_292(
                            __v.as_pointer(),
                            ParameterObject::bind(__tmp_488.as_pointer()),
                            ParameterObject::bind(__tmp_489.as_pointer()),
                            LvalueRef::bind(__tmp_490.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_487)));
            (out).clone()
        }
    });
}
thread_local!(
    pub static none_303: Value<i32> = Rc::new(RefCell::new(-100000_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(96)]
pub struct std_chrono___parsed {
    #[offset(0)]
    pub year: i32,
    #[offset(4)]
    pub century: i32,
    #[offset(8)]
    pub year_of_century: i32,
    #[offset(12)]
    pub week_year: i32,
    #[offset(16)]
    pub week_year_of_century: i32,
    #[offset(20)]
    pub month: i32,
    #[offset(24)]
    pub day: i32,
    #[offset(28)]
    pub weekday: i32,
    #[offset(32)]
    pub day_of_year: i32,
    #[offset(36)]
    pub week_from_sunday: i32,
    #[offset(40)]
    pub week_from_monday: i32,
    #[offset(44)]
    pub week: i32,
    #[offset(48)]
    pub hour: i32,
    #[offset(52)]
    pub hour_of_half: i32,
    #[offset(56)]
    pub half: i32,
    #[offset(60)]
    pub minute: i32,
    #[offset(64)]
    pub second: i32,
    #[offset(72)]
    pub fraction: i64,
    #[offset(80)]
    pub days: i64,
    #[offset(88)]
    pub offset: i32,
    #[offset(92)]
    pub is_negative: bool,
}
impl std_chrono___parsed {
    pub fn has_time(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(this, hour).read() != (-100000 as i32))
            || (field!(this, hour_of_half).read() != (-100000 as i32))
            || (field!(this, minute).read() != (-100000 as i32))
            || (field!(this, second).read() != (-100000 as i32));
    }
    pub fn time(this: LvalueRef<Const<Self>>, good: LvalueRef<bool>) -> i64 {
        let this = this.const_cast();
        let good = good.as_pointer();
        let mut hours: i32 = field!(this, hour).read();
        if (hours == (-100000 as i32)) && (field!(this, hour_of_half).read() != (-100000 as i32)) {
            hours = (field!(this, hour_of_half).read() % 12)
                + (if field!(this, half).read() == 1 {
                    12
                } else {
                    0
                });
        } else if (hours != (-100000 as i32))
            && (field!(this, half).read() != (-100000 as i32))
            && (((hours % 12) + (field!(this, half).read() * 12)) != hours)
        {
            good.write(false);
        }
        let mut seconds: i64 = 0_i64;
        if hours != (-100000 as i32) {
            seconds += (hours as i64) * 3600_i64;
        }
        if field!(this, minute).read() != (-100000 as i32) {
            seconds += (field!(this, minute).read() * 60) as i64;
        }
        if field!(this, second).read() != (-100000 as i32) {
            seconds += field!(this, second).read() as i64;
        }
        return seconds;
    }
    pub fn get_year(this: LvalueRef<Const<Self>>, good: LvalueRef<bool>) -> std_chrono_year {
        let this = this.const_cast();
        let good = good.as_pointer();
        let mut value: i32 = field!(this, year).read();
        if (value == (-100000 as i32)) && (field!(this, year_of_century).read() != (-100000 as i32))
        {
            value = if field!(this, century).read() != (-100000 as i32) {
                (field!(this, century).read() * 100) + field!(this, year_of_century).read()
            } else {
                field!(this, year_of_century).read()
                    + (if field!(this, year_of_century).read() < 69 {
                        2000
                    } else {
                        1900
                    })
            };
        } else if (value == (-100000 as i32)) && (field!(this, century).read() != (-100000 as i32))
        {
            value = field!(this, century).read() * 100;
        } else if (value != (-100000 as i32))
            && ((field!(this, year_of_century).read() != (-100000 as i32))
                && ((((value % 100) + 100) % 100) != field!(this, year_of_century).read()))
        {
            good.write(false);
        }
        if value == (-100000 as i32) {
            good.write(false);
            return {
                let __v: Value<std_chrono_year> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_year::constructor_2(__v.as_pointer(), 0);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return {
            let __v: Value<std_chrono_year> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year::constructor_2(__v.as_pointer(), value);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn date ( this: LvalueRef<Const<Self>> , good: LvalueRef<bool >, ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.const_cast();
        let good = good.as_pointer();
        object!(result, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_1());
        if (field!(this, week_year).read() != (-100000 as i32))
            || ((field!(this, week).read() != (-100000 as i32))
                && (field!(this, week_year_of_century).read() != (-100000 as i32)))
        {
            let mut iso_year: i32 = if field!(this, week_year).read() != (-100000 as i32) {
                field!(this, week_year).read()
            } else {
                field!(this, week_year_of_century).read()
                    + (if field!(this, week_year_of_century).read() < 69 {
                        2000
                    } else {
                        1900
                    })
            };
            if (field!(this, week).read() == (-100000 as i32))
                || (field!(this, weekday).read() == (-100000 as i32))
            {
                good.write(false);
                return *result.borrow();
            }
            let first : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_493: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_492: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_491: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_491 = Rc::new(RefCell::new(  { temporary!(__tmp_492 = Rc::new(RefCell::new(  { temporary!(__tmp_493, std_chrono_year::constructor_2(__tmp_493.as_pointer(), iso_year ) ); operator_div_219 ( LvalueRef ::bind ( __tmp_493.as_pointer() ) , LvalueRef ::bind ( January_229.with(|v| v.as_pointer()) ) , ) }   ))); operator_div_221 ( LvalueRef ::bind ( __tmp_492.as_pointer() ) , 4 , ) }   )))) , ) }   } )) ;
            object!(
                start,
                std_chrono_weekday::constructor_3(LvalueRef::bind(first.as_pointer()))
            );
            {
                temporary!(__tmp_496: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_495: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_498: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_497: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_494: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_500: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_499: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = {
                    temporary!(
                        __tmp_494 = Rc::new(RefCell::new({
                            temporary!(
                                __tmp_495 = Rc::new(RefCell::new({
                                    temporary!(
                                        __tmp_496 = Rc::new(RefCell::new({
                                            operator_sub_202(
                                                LvalueRef::bind(start.as_pointer()),
                                                LvalueRef::bind(
                                                    Monday_231.with(|v| v.as_pointer()),
                                                ),
                                            )
                                        }))
                                    );
                                    operator_sub_119(
                                        LvalueRef::bind(first.as_pointer()),
                                        LvalueRef::bind(__tmp_496.as_pointer()),
                                    )
                                }))
                            );
                            temporary!(
                                __tmp_497,
                                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                                    __tmp_497.as_pointer(),
                                    LvalueRef::bind(temporary!(
                                        __tmp_498 = Rc::new(RefCell::new(
                                            (field!(this, week).read() - 1) * 7
                                        ))
                                    ))
                                )
                            );
                            operator_add_116(
                                LvalueRef::bind(__tmp_495.as_pointer()),
                                LvalueRef::bind(__tmp_497.as_pointer()),
                            )
                        }))
                    );
                    temporary!(
                        __tmp_499 = Rc::new(RefCell::new({
                            temporary!(
                                __tmp_500,
                                std_chrono_weekday::constructor_2(
                                    __tmp_500.as_pointer(),
                                    field!(this, weekday).read() as u32
                                )
                            );
                            operator_sub_202(
                                LvalueRef::bind(__tmp_500.as_pointer()),
                                LvalueRef::bind(Monday_231.with(|v| v.as_pointer())),
                            )
                        }))
                    );
                    operator_add_116(
                        LvalueRef::bind(__tmp_494.as_pointer()),
                        LvalueRef::bind(__tmp_499.as_pointer()),
                    )
                };
                (*result.borrow_mut()) = __rhs
            };
            return *result.borrow();
        }
        let y: Value<std_chrono_year> = Rc::new(RefCell::new({
            std_chrono___parsed::get_year(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((good).clone()),
            )
        }));
        if !(good.read()) {
            return *result.borrow();
        }
        if (field!(this, month).read() != (-100000 as i32))
            && (field!(this, day).read() != (-100000 as i32))
        {
            object!(ymd, std_chrono_year_month_day, |ymd| {
                temporary!(__tmp_501: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_502: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_chrono_year_month_day::constructor_2(
                    ymd.clone(),
                    LvalueRef::bind(y.as_pointer()),
                    LvalueRef::bind(temporary!(
                        __tmp_501,
                        std_chrono_month::constructor_2(
                            __tmp_501.as_pointer(),
                            field!(this, month).read() as u32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_502,
                        std_chrono_day::constructor_2(
                            __tmp_502.as_pointer(),
                            field!(this, day).read() as u32
                        )
                    )),
                )
            });
            if !({ std_chrono_year_month_day::ok(LvalueRef::bind(ymd.as_pointer())) }) {
                good.write(false);
                return *result.borrow();
            }
            let __rhs = {
                std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(ymd .as_pointer() ) , )
            };
            (*result.borrow_mut()) = __rhs;
        } else if field!(this, day_of_year).read() != (-100000 as i32) {
            if (field!(this, day_of_year).read() < 1)
                || (field!(this, day_of_year).read()
                    > (if { std_chrono_year::is_leap(LvalueRef::bind(y.as_pointer())) } {
                        366
                    } else {
                        365
                    }))
            {
                good.write(false);
                return *result.borrow();
            }
            {
                temporary!(__tmp_505: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_504: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_503: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_507: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_506: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = {
                    temporary!(
                        __tmp_503 = Rc::new(RefCell::new({
                            std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_504 = Rc::new(RefCell::new(  { temporary!(__tmp_505 = Rc::new(RefCell::new(  { operator_div_219 ( LvalueRef ::bind ( y .as_pointer() ) , LvalueRef ::bind ( January_229.with(|v| v.as_pointer()) ) , ) }   ))); operator_div_221 ( LvalueRef ::bind ( __tmp_505.as_pointer() ) , 1 , ) }   )))) , )
                        }))
                    );
                    temporary!(
                        __tmp_506,
                        std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                            __tmp_506.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_507 =
                                    Rc::new(RefCell::new(field!(this, day_of_year).read() - 1))
                            ))
                        )
                    );
                    operator_add_116(
                        LvalueRef::bind(__tmp_503.as_pointer()),
                        LvalueRef::bind(__tmp_506.as_pointer()),
                    )
                };
                (*result.borrow_mut()) = __rhs
            };
        } else if (field!(this, weekday).read() != (-100000 as i32))
            && ((field!(this, week_from_sunday).read() != (-100000 as i32))
                || (field!(this, week_from_monday).read() != (-100000 as i32)))
        {
            let mut sunday: bool = field!(this, week_from_sunday).read() != (-100000 as i32);
            let start: Value<std_chrono_weekday> = Rc::new(RefCell::new(if sunday {
                Sunday_230.with(|rc| *rc.borrow())
            } else {
                Monday_231.with(|rc| *rc.borrow())
            }));
            let first : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_509: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_510: Value<std_chrono_weekday_indexed > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_508: Value<std_chrono_year_month_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_508 = Rc::new(RefCell::new(  { temporary!(__tmp_509 = Rc::new(RefCell::new(  { operator_div_219 ( LvalueRef ::bind ( y .as_pointer() ) , LvalueRef ::bind ( January_229.with(|v| v.as_pointer()) ) , ) }   ))); temporary!(__tmp_510 = Rc::new(RefCell::new(  { std_chrono_weekday :: operator_index_15 ( LvalueRef::bind(start .as_pointer() ) , 1_u32 , ) }   ))); operator_div_222 ( LvalueRef ::bind ( __tmp_509.as_pointer() ) , LvalueRef ::bind ( __tmp_510.as_pointer() ) , ) }   )))) , ) }   } )) ;
            {
                temporary!(__tmp_513: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_512: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_511: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_515: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_514: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = {
                    temporary!(
                        __tmp_511 = Rc::new(RefCell::new({
                            temporary!(
                                __tmp_512,
                                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                                    __tmp_512.as_pointer(),
                                    LvalueRef::bind(temporary!(
                                        __tmp_513 = Rc::new(RefCell::new(
                                            ((if sunday {
                                                field!(this, week_from_sunday).read()
                                            } else {
                                                field!(this, week_from_monday).read()
                                            }) - 1)
                                                * 7
                                        ))
                                    ))
                                )
                            );
                            operator_add_116(
                                LvalueRef::bind(first.as_pointer()),
                                LvalueRef::bind(__tmp_512.as_pointer()),
                            )
                        }))
                    );
                    temporary!(
                        __tmp_514 = Rc::new(RefCell::new({
                            temporary!(
                                __tmp_515,
                                std_chrono_weekday::constructor_2(
                                    __tmp_515.as_pointer(),
                                    field!(this, weekday).read() as u32
                                )
                            );
                            operator_sub_202(
                                LvalueRef::bind(__tmp_515.as_pointer()),
                                LvalueRef::bind(start.as_pointer()),
                            )
                        }))
                    );
                    operator_add_116(
                        LvalueRef::bind(__tmp_511.as_pointer()),
                        LvalueRef::bind(__tmp_514.as_pointer()),
                    )
                };
                (*result.borrow_mut()) = __rhs
            };
            if {
                temporary!(__tmp_517: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_516: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                !({
                    std_chrono_year::operator_eq(
                        LvalueRef::bind(temporary!(
                            __tmp_516 = Rc::new(RefCell::new({
                                std_chrono_year_month_day::year(LvalueRef::bind(temporary!(
                                    __tmp_517,
                                    std_chrono_year_month_day::constructor_3(
                                        __tmp_517.as_pointer(),
                                        LvalueRef::bind(result.as_pointer())
                                    )
                                )))
                            }))
                        )),
                        LvalueRef::bind(y.as_pointer()),
                    )
                })
            } {
                good.write(false);
            }
        } else {
            good.write(false);
        }
        return *result.borrow();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_chrono___parsed {
    fn default() -> Self {
        {
            std_chrono___parsed {
                year: (-100000 as i32),
                century: (-100000 as i32),
                year_of_century: (-100000 as i32),
                week_year: (-100000 as i32),
                week_year_of_century: (-100000 as i32),
                month: (-100000 as i32),
                day: (-100000 as i32),
                weekday: (-100000 as i32),
                day_of_year: (-100000 as i32),
                week_from_sunday: (-100000 as i32),
                week_from_monday: (-100000 as i32),
                week: (-100000 as i32),
                hour: (-100000 as i32),
                hour_of_half: (-100000 as i32),
                half: (-100000 as i32),
                minute: (-100000 as i32),
                second: (-100000 as i32),
                fraction: 0_i64,
                days: ((-100000 as i32) as i64),
                offset: (-100000 as i32),
                is_negative: false,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_chrono___time_reader_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    in__: Ptr<Stream>,
    #[offset(8)]
    #[byte_size(8)]
    parsed_: Ptr<std_chrono___parsed>,
    #[offset(16)]
    #[byte_size(8)]
    name_: Ptr<Vec<i8>>,
    #[offset(24)]
    digits_: u32,
    #[offset(28)]
    good_: bool,
}
impl std_chrono___time_reader_char__std_char_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        in_: LvalueRef<Stream>,
        parsed: LvalueRef<std_chrono___parsed>,
        name: LvalueRef<Vec<i8>>,
        mut digits: u32,
    ) {
        let in_ = in_.as_pointer();
        let parsed = parsed.as_pointer();
        let name = name.as_pointer();
        field!(this, in__).write((in_).clone());
        field!(this, parsed_).write((parsed).clone());
        field!(this, name_).write((name).clone());
        field!(this, digits_).write(digits);
        field!(this, good_).write(true);
    }
    pub fn read(this: LvalueRef<Self>, mut format: Ptr<i8>) -> bool {
        let this = this.as_pointer();
        'loop_: while (((format.read()) as i32) != (0_i8 as i32)) && (field!(this, good_).read()) {
            let mut c: i8 = format.read();
            format.prefix_inc();
            if (c as i32) == (('%' as i8) as i32) {
                let mut width: i32 = 0;
                let mut has_width: bool = false;
                let mut modifier: i8 = 0_i8;
                'loop_: while (((format.read()) as i32) >= (('0' as i8) as i32))
                    && (((format.read()) as i32) <= (('9' as i8) as i32))
                {
                    width = { width * 10 } + { ((format.read()) as i32) - (('0' as i8) as i32) };
                    has_width = true;
                    format.prefix_inc();
                }
                if (((format.read()) as i32) == (('E' as i8) as i32))
                    || (((format.read()) as i32) == (('O' as i8) as i32))
                {
                    modifier = (format.read()) as i8;
                    format.prefix_inc();
                }
                if ((format.read()) as i32) == (0_i8 as i32) {
                    return false;
                }
                ({
                    std_chrono___time_reader_char__std_char_traits_char__::convert(
                        LvalueRef::bind(this.clone()),
                        (format.read()) as i8,
                        modifier,
                        if has_width { width } else { 0 },
                    )
                });
                format.prefix_inc();
            } else if { std_chrono___time_reader_char__std_char_traits_char__::is_space(c) } {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::skip_spaces(
                        LvalueRef::bind(this.clone()),
                    )
                };
            } else if (!({
                std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                    this.clone(),
                ))
            })) && ((({
                std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32)
                == (c as i32))
            {
                field!(this, in__)
                    .cloned()
                    .with_mut(|__v: &mut Stream| __v.get());
            } else {
                field!(this, good_).write(false);
            }
        }
        return field!(this, good_).read();
    }
    fn is_space(mut c: i8) -> bool {
        return ((c as i32) == ((' ' as i8) as i32))
            || (((c as i32) >= (('\t' as i8) as i32)) && ((c as i32) <= (('\r' as i8) as i32)));
    }
    fn at_end(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_518: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_519: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (!((*field!(this, in__).cloned().upgrade().deref()).is_good()))
                || ({
                    temporary!(
                        __tmp_518 = Rc::new(RefCell::new(
                            field!(this, in__)
                                .cloned()
                                .with_mut(|__v: &mut Stream| __v.peek())
                        ))
                    );
                    temporary!(
                        __tmp_519 = Rc::new(RefCell::new(({ char_traits_eof_304() }) as i32))
                    );
                    char_traits_eq_int_type_305(
                        LvalueRef::bind(__tmp_518.as_pointer()),
                        LvalueRef::bind(__tmp_519.as_pointer()),
                    )
                })
        };
    }
    fn peek(this: LvalueRef<Self>) -> i8 {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_520: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_520 = Rc::new(RefCell::new(
                        field!(this, in__)
                            .cloned()
                            .with_mut(|__v: &mut Stream| __v.peek())
                    ))
                );
                char_traits_to_char_type_306(LvalueRef::bind(__tmp_520.as_pointer()))
            }) as i8
        };
    }
    fn skip_spaces(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while (!({
            std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                this.clone(),
            ))
        })) && ({
            std_chrono___time_reader_char__std_char_traits_char__::is_space({
                std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this.clone(),
                ))
            })
        }) {
            field!(this, in__)
                .cloned()
                .with_mut(|__v: &mut Stream| __v.get());
        }
    }
    fn digit(this: LvalueRef<Self>, value: LvalueRef<i32>) -> bool {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                this.clone(),
            ))
        }) || ((({
            std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                this.clone(),
            ))
        }) as i32)
            < (('0' as i8) as i32))
            || ((({
                std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32)
                > (('9' as i8) as i32))
        {
            return false;
        }
        let __rhs = (({
            std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                this.clone(),
            ))
        }) as i32)
            - (('0' as i8) as i32);
        value.write(__rhs);
        field!(this, in__)
            .cloned()
            .with_mut(|__v: &mut Stream| __v.get());
        return true;
    }
    fn number(
        this: LvalueRef<Self>,
        to: LvalueRef<i32>,
        mut width: i32,
        mut min: i32,
        mut max: i32,
        mut is_signed: bool,
    ) {
        let this = this.as_pointer();
        let to = to.as_pointer();
        let mut value: i64 = 0_i64;
        let mut count: i32 = 0;
        let mut negative: bool = false;
        if (is_signed)
            && (!({
                std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                    this.clone(),
                ))
            }))
            && (((({
                std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32)
                == (('-' as i8) as i32))
                || ((({
                    std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                        this.clone(),
                    ))
                }) as i32)
                    == (('+' as i8) as i32)))
        {
            negative = (({
                std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32)
                == (('-' as i8) as i32);
            field!(this, in__)
                .cloned()
                .with_mut(|__v: &mut Stream| __v.get());
            width.prefix_dec();
        }
        {
            let next: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while (count < width)
                && ({
                    std_chrono___time_reader_char__std_char_traits_char__::digit(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(next.as_pointer()),
                    )
                })
            {
                'for_body: {
                    value = (value * 10_i64) + ((*next.borrow()) as i64);
                }
                count.prefix_inc();
            }
        }
        value = if negative { -value } else { value };
        if (count == 0) || (value < (min as i64)) || (value > (max as i64)) {
            field!(this, good_).write(false);
        } else {
            to.write(value as i32);
        }
    }
    fn expect(this: LvalueRef<Self>, mut c: i8) {
        let this = this.as_pointer();
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                this.clone(),
            ))
        }) || ((({
            std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                this.clone(),
            ))
        }) as i32)
            != (c as i32))
        {
            field!(this, good_).write(false);
        } else {
            field!(this, in__)
                .cloned()
                .with_mut(|__v: &mut Stream| __v.get());
        }
    }
    fn lower(mut c: i8) -> i8 {
        return if ((c as i32) >= (('A' as i8) as i32)) && ((c as i32) <= (('Z' as i8) as i32)) {
            (((c as i32) - (('A' as i8) as i32)) + (('a' as i8) as i32)) as i8
        } else {
            c as i8
        };
    }
    fn expect_letter(this: LvalueRef<Self>, mut c: i8) {
        let this = this.as_pointer();
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                this.clone(),
            ))
        }) || ((({
            std_chrono___time_reader_char__std_char_traits_char__::lower({
                std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this.clone(),
                ))
            })
        }) as i32)
            != (c as i32))
        {
            field!(this, good_).write(false);
        } else {
            field!(this, in__)
                .cloned()
                .with_mut(|__v: &mut Stream| __v.get());
        }
    }
    fn offset(this: LvalueRef<Self>, mut with_colon: bool) {
        let this = this.as_pointer();
        let mut sign: i32 = 1;
        if (!({
            std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                this.clone(),
            ))
        })) && (((({
            std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                this.clone(),
            ))
        }) as i32)
            == (('-' as i8) as i32))
            || ((({
                std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32)
                == (('+' as i8) as i32)))
        {
            sign = if (({
                std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32)
                == (('-' as i8) as i32)
            {
                -1_i32
            } else {
                1
            };
            field!(this, in__)
                .cloned()
                .with_mut(|__v: &mut Stream| __v.get());
        }
        let hours: Value<i32> = Rc::new(RefCell::new(0));
        let minutes: Value<i32> = Rc::new(RefCell::new(0));
        if with_colon {
            {
                std_chrono___time_reader_char__std_char_traits_char__::number(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(hours.as_pointer()),
                    2,
                    0,
                    99,
                    false,
                )
            };
            if (field!(this, good_).read())
                && (!({
                    std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                        this.clone(),
                    ))
                }))
                && ((({
                    std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                        this.clone(),
                    ))
                }) as i32)
                    == ((':' as i8) as i32))
            {
                field!(this, in__)
                    .cloned()
                    .with_mut(|__v: &mut Stream| __v.get());
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(minutes.as_pointer()),
                        2,
                        0,
                        59,
                        false,
                    )
                };
            }
        } else {
            let ones: Value<i32> = Rc::new(RefCell::new(0));
            if (!({
                std_chrono___time_reader_char__std_char_traits_char__::digit(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(hours.as_pointer()),
                )
            })) || (!({
                std_chrono___time_reader_char__std_char_traits_char__::digit(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(ones.as_pointer()),
                )
            })) {
                field!(this, good_).write(false);
                return;
            }
            (*hours.borrow_mut()) = { ((*hours.borrow()) * 10) + (*ones.borrow()) };
            if (!({
                std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                    this.clone(),
                ))
            })) && ((({
                std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32)
                >= (('0' as i8) as i32))
                && ((({
                    std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                        this.clone(),
                    ))
                }) as i32)
                    <= (('9' as i8) as i32))
            {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(minutes.as_pointer()),
                        2,
                        0,
                        59,
                        false,
                    )
                };
            }
        }
        if field!(this, good_).read() {
            field!(field!(this, parsed_).cloned(), offset)
                .write({ sign * (((*hours.borrow()) * 60) + (*minutes.borrow())) });
        }
    }
    fn seconds(this: LvalueRef<Self>, mut width: i32, mut modifier: i8) {
        let this = this.as_pointer();
        {
            std_chrono___time_reader_char__std_char_traits_char__::number(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), second)),
                if width != 0 {
                    libcc2rs::min(width, 2)
                } else {
                    2
                },
                0,
                60,
                false,
            )
        };
        if (!(field!(this, good_).read()))
            || (field!(this, digits_).read() == 0_u32)
            || ((modifier as i32) == (('O' as i8) as i32))
            || ({
                std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                    this.clone(),
                ))
            })
            || (((({
                std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32)
                != (('.' as i8) as i32))
                && ((({
                    std_chrono___time_reader_char__std_char_traits_char__::peek(LvalueRef::bind(
                        this.clone(),
                    ))
                }) as i32)
                    != ((',' as i8) as i32)))
        {
            return;
        }
        field!(this, in__)
            .cloned()
            .with_mut(|__v: &mut Stream| __v.get());
        let mut fraction: i64 = 0_i64;
        let mut count: u32 = 0_u32;
        {
            let next: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while (count < field!(this, digits_).read())
                && ({
                    std_chrono___time_reader_char__std_char_traits_char__::digit(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(next.as_pointer()),
                    )
                })
            {
                'for_body: {
                    fraction = (fraction * 10_i64) + ((*next.borrow()) as i64);
                }
                count.prefix_inc();
            }
        }
        if count == 0_u32 {
            field!(this, good_).write(false);
        }
        'loop_: while count < field!(this, digits_).read() {
            'for_body: {
                fraction *= 10_i64;
            }
            count.prefix_inc();
        }
        field!(field!(this, parsed_).cloned(), fraction).write(fraction);
    }
    fn all(this: LvalueRef<Self>, mut format: Ptr<i8>) {
        let this = this.as_pointer();
        'loop_: while (((format.read()) as i32) != (('\0' as i8) as i32))
            && (field!(this, good_).read())
        {
            'for_body: {
                if ((format.read()) as i32) == (('%' as i8) as i32) {
                    format.prefix_inc();
                    {
                        std_chrono___time_reader_char__std_char_traits_char__::convert(
                            LvalueRef::bind(this.clone()),
                            format.read(),
                            0_i8,
                            0,
                        )
                    };
                } else if ((format.read()) as i32) == ((' ' as i8) as i32) {
                    {
                        std_chrono___time_reader_char__std_char_traits_char__::skip_spaces(
                            LvalueRef::bind(this.clone()),
                        )
                    };
                } else {
                    {
                        std_chrono___time_reader_char__std_char_traits_char__::expect(
                            LvalueRef::bind(this.clone()),
                            format.read(),
                        )
                    };
                }
            }
            format.prefix_inc();
        }
    }
    fn convert(this: LvalueRef<Self>, mut letter: i8, mut modifier: i8, mut width: i32) {
        let this = this.as_pointer();
        switch!(match letter as i32 {
            __v if __v == (('a' as i8) as i32) || __v == (('A' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::word_11_const_char_ptr_ptr__unsigned_int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!(field!(this , parsed_).cloned() , weekday) ) , 7 , FnPtr::<fn(u32 ,) -> Ptr< i8 > >::new(__weekday_name_245) , )
                };
                break;
            }
            __v if __v == (('b' as i8) as i32)
                || __v == (('B' as i8) as i32)
                || __v == (('h' as i8) as i32) =>
            {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::word_11_class__lambda_at_bits_cpp2rust_chrono_parse_h_340_12_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!(field!(this , parsed_).cloned() , month) ) , 12 , FnPtr::<fn(u32 ,) -> Ptr< i8 > >::new ( | mut i : u32 , | -> Ptr< i8 > { { return   { __month_name_246 ( ( i ) . wrapping_add ( 1_u32 ) , ) }   ;
} } ) , )
                };
                if field!(this, good_).read() {
                    field!(field!(this, parsed_).cloned(), month).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                }
                break;
            }
            __v if __v == (('c' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::all(
                        LvalueRef::bind(this.clone()),
                        Ptr::<i8>::from_string_literal(b"%a %b %e %T %Y"),
                    )
                };
                break;
            }
            __v if __v == (('C' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), century)),
                        if width != 0 { width } else { 2 },
                        -99_i32,
                        99,
                        true,
                    )
                };
                break;
            }
            __v if __v == (('d' as i8) as i32) || __v == (('e' as i8) as i32) => {
                if (letter as i32) == (('e' as i8) as i32) {
                    {
                        std_chrono___time_reader_char__std_char_traits_char__::skip_spaces(
                            LvalueRef::bind(this.clone()),
                        )
                    };
                }
                ({
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), day)),
                        if width != 0 { width } else { 2 },
                        1,
                        31,
                        false,
                    )
                });
                break;
            }
            __v if __v == (('D' as i8) as i32) || __v == (('x' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::all(
                        LvalueRef::bind(this.clone()),
                        Ptr::<i8>::from_string_literal(b"%m/%d/%y"),
                    )
                };
                break;
            }
            __v if __v == (('F' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), year)),
                        if width != 0 { width } else { 4 },
                        -32767_i32,
                        32767,
                        true,
                    )
                };
                if field!(this, good_).read() {
                    {
                        std_chrono___time_reader_char__std_char_traits_char__::all(
                            LvalueRef::bind(this.clone()),
                            Ptr::<i8>::from_string_literal(b"-%m-%d"),
                        )
                    };
                }
                break;
            }
            __v if __v == (('g' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(
                            field!(this, parsed_).cloned(),
                            week_year_of_century
                        )),
                        if width != 0 { width } else { 2 },
                        0,
                        99,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('G' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), week_year)),
                        if width != 0 { width } else { 4 },
                        -32767_i32,
                        32767,
                        true,
                    )
                };
                break;
            }
            __v if __v == (('H' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), hour)),
                        if width != 0 { width } else { 2 },
                        0,
                        23,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('I' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), hour_of_half)),
                        if width != 0 { width } else { 2 },
                        1,
                        12,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('j' as i8) as i32) => {
                {
                    let value: Value<i32> = Rc::new(RefCell::new(0));
                    {
                        std_chrono___time_reader_char__std_char_traits_char__::number(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind(value.as_pointer()),
                            if width != 0 { width } else { 3 },
                            0,
                            999999999,
                            false,
                        )
                    };
                    field!(field!(this, parsed_).cloned(), day_of_year).write({ *value.borrow() });
                    field!(field!(this, parsed_).cloned(), days)
                        .write({ (*value.borrow()) as i64 });
                    break;
                }
            }
            __v if __v == (('m' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), month)),
                        if width != 0 { width } else { 2 },
                        1,
                        12,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('M' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), minute)),
                        if width != 0 { width } else { 2 },
                        0,
                        59,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('n' as i8) as i32) => {
                if ({
                    std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                        this.clone(),
                    ))
                }) || (!({
                    std_chrono___time_reader_char__std_char_traits_char__::is_space({
                        std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this.clone()),
                        )
                    })
                })) {
                    field!(this, good_).write(false);
                } else {
                    field!(this, in__)
                        .cloned()
                        .with_mut(|__v: &mut Stream| __v.get());
                }
                break;
            }
            __v if __v == (('p' as i8) as i32) => {
                {
                    let mut half: i8 = if {
                        std_chrono___time_reader_char__std_char_traits_char__::at_end(
                            LvalueRef::bind(this.clone()),
                        )
                    } {
                        '\0' as i8
                    } else {
                        {
                            std_chrono___time_reader_char__std_char_traits_char__::lower({
                                std_chrono___time_reader_char__std_char_traits_char__::peek(
                                    LvalueRef::bind(this.clone()),
                                )
                            })
                        }
                    };
                    if ((half as i32) != (('a' as i8) as i32))
                        && ((half as i32) != (('p' as i8) as i32))
                    {
                        field!(this, good_).write(false);
                        break;
                    }
                    field!(this, in__)
                        .cloned()
                        .with_mut(|__v: &mut Stream| __v.get());
                    {
                        std_chrono___time_reader_char__std_char_traits_char__::expect_letter(
                            LvalueRef::bind(this.clone()),
                            'm' as i8,
                        )
                    };
                    field!(field!(this, parsed_).cloned(), half).write(
                        if (half as i32) == (('p' as i8) as i32) {
                            1
                        } else {
                            0
                        },
                    );
                    break;
                }
            }
            __v if __v == (('r' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::all(
                        LvalueRef::bind(this.clone()),
                        Ptr::<i8>::from_string_literal(b"%I:%M:%S %p"),
                    )
                };
                break;
            }
            __v if __v == (('R' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::all(
                        LvalueRef::bind(this.clone()),
                        Ptr::<i8>::from_string_literal(b"%H:%M"),
                    )
                };
                break;
            }
            __v if __v == (('S' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::seconds(
                        LvalueRef::bind(this.clone()),
                        width,
                        modifier,
                    )
                };
                break;
            }
            __v if __v == (('t' as i8) as i32) => {
                if (!({
                    std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                        this.clone(),
                    ))
                })) && ({
                    std_chrono___time_reader_char__std_char_traits_char__::is_space({
                        std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this.clone()),
                        )
                    })
                }) {
                    field!(this, in__)
                        .cloned()
                        .with_mut(|__v: &mut Stream| __v.get());
                }
                break;
            }
            __v if __v == (('T' as i8) as i32) || __v == (('X' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::all(
                        LvalueRef::bind(this.clone()),
                        Ptr::<i8>::from_string_literal(b"%H:%M:%S"),
                    )
                };
                break;
            }
            __v if __v == (('u' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), weekday)),
                        if width != 0 { width } else { 1 },
                        1,
                        7,
                        false,
                    )
                };
                if field!(this, good_).read() {
                    {
                        field!(field!(this, parsed_).cloned(), weekday)
                            .with_mut(|__v| *__v = *__v % 7)
                    };
                }
                break;
            }
            __v if __v == (('w' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), weekday)),
                        if width != 0 { width } else { 1 },
                        0,
                        6,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('U' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(
                            field!(this, parsed_).cloned(),
                            week_from_sunday
                        )),
                        if width != 0 { width } else { 2 },
                        0,
                        53,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('V' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), week)),
                        if width != 0 { width } else { 2 },
                        1,
                        53,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('W' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(
                            field!(this, parsed_).cloned(),
                            week_from_monday
                        )),
                        if width != 0 { width } else { 2 },
                        0,
                        53,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('y' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(
                            field!(this, parsed_).cloned(),
                            year_of_century
                        )),
                        if width != 0 { width } else { 2 },
                        0,
                        99,
                        false,
                    )
                };
                break;
            }
            __v if __v == (('Y' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::number(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(field_ptr!(field!(this, parsed_).cloned(), year)),
                        if width != 0 { width } else { 4 },
                        -32767_i32,
                        32767,
                        true,
                    )
                };
                break;
            }
            __v if __v == (('z' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::offset(
                        LvalueRef::bind(this.clone()),
                        (modifier as i32) != 0,
                    )
                };
                break;
            }
            __v if __v == (('Z' as i8) as i32) => {
                field!(this, name_).cloned().with_mut(|__b0| {
                    (*__b0).clear();
                    (*__b0).push(0)
                });
                'loop_: while (!({
                    std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                        this.clone(),
                    ))
                })) && ((((({
                    std_chrono___time_reader_char__std_char_traits_char__::lower({
                        std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this.clone()),
                        )
                    })
                }) as i32)
                    >= (('a' as i8) as i32))
                    && ((({
                        std_chrono___time_reader_char__std_char_traits_char__::lower({
                            std_chrono___time_reader_char__std_char_traits_char__::peek(
                                LvalueRef::bind(this.clone()),
                            )
                        })
                    }) as i32)
                        <= (('z' as i8) as i32)))
                    || (((({
                        std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this.clone()),
                        )
                    }) as i32)
                        >= (('0' as i8) as i32))
                        && ((({
                            std_chrono___time_reader_char__std_char_traits_char__::peek(
                                LvalueRef::bind(this.clone()),
                            )
                        }) as i32)
                            <= (('9' as i8) as i32)))
                    || ((({
                        std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this.clone()),
                        )
                    }) as i32)
                        == (('_' as i8) as i32))
                    || ((({
                        std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this.clone()),
                        )
                    }) as i32)
                        == (('/' as i8) as i32))
                    || ((({
                        std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this.clone()),
                        )
                    }) as i32)
                        == (('+' as i8) as i32))
                    || ((({
                        std_chrono___time_reader_char__std_char_traits_char__::peek(
                            LvalueRef::bind(this.clone()),
                        )
                    }) as i32)
                        == (('-' as i8) as i32)))
                {
                    {
                        let mut __tmp_521 = {
                            {
                                std_chrono___time_reader_char__std_char_traits_char__::peek(
                                    LvalueRef::bind(this.clone()),
                                )
                            }
                        };
                        field!(this, name_)
                            .cloned()
                            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&[__tmp_521]));
                    };
                    field!(this, in__)
                        .cloned()
                        .with_mut(|__v: &mut Stream| __v.get());
                }
                field!(this, good_)
                    .write({ !((*field!(this, name_).cloned().upgrade().deref()).len() <= 1) });
                break;
            }
            __v if __v == (('%' as i8) as i32) => {
                {
                    std_chrono___time_reader_char__std_char_traits_char__::expect(
                        LvalueRef::bind(this.clone()),
                        '%' as i8,
                    )
                };
                break;
            }
            _ => {
                field!(this, good_).write(false);
            }
        });
    }
    fn word_11_const_char_ptr_ptr__unsigned_int_(
        this: LvalueRef<Self>,
        to: LvalueRef<i32>,
        mut count: i32,
        mut get: FnPtr<fn(u32) -> Ptr<i8>>,
    ) {
        let this = this.as_pointer();
        let to = to.as_pointer();
        let read: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_read = DestroyGuard::new(&read);
        'loop_: while (((*read.borrow()).len() - 1) < 3_usize)
            && (!({
                std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                    this.clone(),
                ))
            }))
        {
            {
                let mut __tmp_522 = {
                    {
                        std_chrono___time_reader_char__std_char_traits_char__::lower({
                            std_chrono___time_reader_char__std_char_traits_char__::peek(
                                LvalueRef::bind(this.clone()),
                            )
                        })
                    }
                };
                (*read.borrow_mut()).append_chars(&[__tmp_522]);
            };
            field!(this, in__)
                .cloned()
                .with_mut(|__v: &mut Stream| __v.get());
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < count {
                'for_body: {
                    object!(
                        name,
                        std_basic_string_view_char__std_char_traits_char__::constructor_4({
                            get.call(i as u32)
                        })
                    );
                    let mut same: bool = ((*read.borrow()).len() - 1) == 3_usize;
                    {
                        let mut n: usize = 0_usize;
                        'loop_: while (same) && (n < 3_usize) {
                            'for_body: {
                                same = (({
                                    std_chrono___time_reader_char__std_char_traits_char__::lower (  (  { std_basic_string_view_char__std_char_traits_char__ :: operator_index ( LvalueRef::bind(name .as_pointer() ) , n , ) }   ).const_cast().read()  , )
                                }) as i32)
                                    == ({ (*read.borrow())[n] } as i32);
                            }
                            n.prefix_inc();
                        }
                    }
                    if !(same) {
                        break 'for_body;
                    }
                    to.write(i);
                    if (({
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            name.as_pointer(),
                        ))
                    }) == 3_usize)
                        || ({
                            std_chrono___time_reader_char__std_char_traits_char__::at_end(
                                LvalueRef::bind(this.clone()),
                            )
                        })
                        || ((({
                            std_chrono___time_reader_char__std_char_traits_char__::lower({
                                std_chrono___time_reader_char__std_char_traits_char__::peek(
                                    LvalueRef::bind(this.clone()),
                                )
                            })
                        }) as i32)
                            != ((({
                                std_basic_string_view_char__std_char_traits_char__::operator_index(
                                    LvalueRef::bind(name.as_pointer()),
                                    3_usize,
                                )
                            })
                            .const_cast()
                            .read()) as i32))
                    {
                        return;
                    }
                    {
                        let mut n: usize = 3_usize;
                        'loop_: while n
                            < ({
                                std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind(name.as_pointer()),
                                )
                            })
                        {
                            'for_body: {
                                {
                                    std_chrono___time_reader_char__std_char_traits_char__::expect_letter ( LvalueRef::bind(this.clone()) ,  (  { std_basic_string_view_char__std_char_traits_char__ :: operator_index ( LvalueRef::bind(name .as_pointer() ) , n , ) }   ).const_cast().read()  , )
                                };
                            }
                            n.prefix_inc();
                        }
                    };
                    return;
                }
                i.prefix_inc();
            }
        }
        field!(this, good_).write(false);
    }
    fn word_11_class__lambda_at_bits_cpp2rust_chrono_parse_h_340_12_(
        this: LvalueRef<Self>,
        to: LvalueRef<i32>,
        mut count: i32,
        get: FnPtr<fn(u32) -> Ptr<i8>>,
    ) {
        let this = this.as_pointer();
        let to = to.as_pointer();
        let get: Value<FnPtr<fn(u32) -> Ptr<i8>>> = Rc::new(RefCell::new(get));
        let read: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_read = DestroyGuard::new(&read);
        'loop_: while (((*read.borrow()).len() - 1) < 3_usize)
            && (!({
                std_chrono___time_reader_char__std_char_traits_char__::at_end(LvalueRef::bind(
                    this.clone(),
                ))
            }))
        {
            {
                let mut __tmp_523 = {
                    {
                        std_chrono___time_reader_char__std_char_traits_char__::lower({
                            std_chrono___time_reader_char__std_char_traits_char__::peek(
                                LvalueRef::bind(this.clone()),
                            )
                        })
                    }
                };
                (*read.borrow_mut()).append_chars(&[__tmp_523]);
            };
            field!(this, in__)
                .cloned()
                .with_mut(|__v: &mut Stream| __v.get());
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < count {
                'for_body: {
                    object!(
                        name,
                        std_basic_string_view_char__std_char_traits_char__::constructor_4({
                            { (*get.borrow()).call(i as u32) }
                        })
                    );
                    let mut same: bool = ((*read.borrow()).len() - 1) == 3_usize;
                    {
                        let mut n: usize = 0_usize;
                        'loop_: while (same) && (n < 3_usize) {
                            'for_body: {
                                same = (({
                                    std_chrono___time_reader_char__std_char_traits_char__::lower (  (  { std_basic_string_view_char__std_char_traits_char__ :: operator_index ( LvalueRef::bind(name .as_pointer() ) , n , ) }   ).const_cast().read()  , )
                                }) as i32)
                                    == ({ (*read.borrow())[n] } as i32);
                            }
                            n.prefix_inc();
                        }
                    }
                    if !(same) {
                        break 'for_body;
                    }
                    to.write(i);
                    if (({
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            name.as_pointer(),
                        ))
                    }) == 3_usize)
                        || ({
                            std_chrono___time_reader_char__std_char_traits_char__::at_end(
                                LvalueRef::bind(this.clone()),
                            )
                        })
                        || ((({
                            std_chrono___time_reader_char__std_char_traits_char__::lower({
                                std_chrono___time_reader_char__std_char_traits_char__::peek(
                                    LvalueRef::bind(this.clone()),
                                )
                            })
                        }) as i32)
                            != ((({
                                std_basic_string_view_char__std_char_traits_char__::operator_index(
                                    LvalueRef::bind(name.as_pointer()),
                                    3_usize,
                                )
                            })
                            .const_cast()
                            .read()) as i32))
                    {
                        return;
                    }
                    {
                        let mut n: usize = 3_usize;
                        'loop_: while n
                            < ({
                                std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind(name.as_pointer()),
                                )
                            })
                        {
                            'for_body: {
                                {
                                    std_chrono___time_reader_char__std_char_traits_char__::expect_letter ( LvalueRef::bind(this.clone()) ,  (  { std_basic_string_view_char__std_char_traits_char__ :: operator_index ( LvalueRef::bind(name .as_pointer() ) , n , ) }   ).const_cast().read()  , )
                                };
                            }
                            n.prefix_inc();
                        }
                    };
                    return;
                }
                i.prefix_inc();
            }
        }
        field!(this, good_).write(false);
    }
}
pub fn __make_307(d: LvalueRef<std_chrono_day>, p: LvalueRef<Const<std_chrono___parsed>>) -> bool {
    let d = d.as_pointer();
    let p = p.const_cast();
    let __rhs = {
        let __v: Value<std_chrono_day> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_day::constructor_2(__v.as_pointer(), field!(p, day).read() as u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    d.write(__rhs);
    return { field!(p, day).read() } != { -100000 as i32 };
}
pub fn __make_308(
    m: LvalueRef<std_chrono_month>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let m = m.as_pointer();
    let p = p.const_cast();
    let __rhs = {
        let __v: Value<std_chrono_month> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_month::constructor_2(__v.as_pointer(), field!(p, month).read() as u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    m.write(__rhs);
    return { field!(p, month).read() } != { -100000 as i32 };
}
pub fn __make_309(y: LvalueRef<std_chrono_year>, p: LvalueRef<Const<std_chrono___parsed>>) -> bool {
    let y = y.as_pointer();
    let p = p.const_cast();
    let good: Value<bool> = Rc::new(RefCell::new(true));
    let __rhs = {
        std_chrono___parsed::get_year(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(good.as_pointer()),
        )
    };
    y.write(__rhs);
    return *good.borrow();
}
pub fn __make_310(
    d: LvalueRef<std_chrono_weekday>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_pointer();
    let p = p.const_cast();
    let __rhs = {
        let __v: Value<std_chrono_weekday> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_weekday::constructor_2(__v.as_pointer(), field!(p, weekday).read() as u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    d.write(__rhs);
    return { field!(p, weekday).read() } != { -100000 as i32 };
}
pub fn __make_311(
    d: LvalueRef<std_chrono_month_day>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_pointer();
    let p = p.const_cast();
    let m: Value<std_chrono_month> = Rc::new(RefCell::new(<std_chrono_month>::default()));
    let in_: Value<std_chrono_day> = Rc::new(RefCell::new(<std_chrono_day>::default()));
    let mut good: bool = ({
        __make_308(
            LvalueRef::bind(m.as_pointer()),
            LvalueRef::bind((p).clone()),
        )
    }) && ({
        __make_307(
            LvalueRef::bind(in_.as_pointer()),
            LvalueRef::bind((p).clone()),
        )
    });
    let __rhs = {
        operator_div_220(
            LvalueRef::bind(m.as_pointer()),
            LvalueRef::bind(in_.as_pointer()),
        )
    };
    d.write(__rhs);
    return (good) && ({ std_chrono_month_day::ok(LvalueRef::bind((d).clone())) });
}
pub fn __make_312(
    d: LvalueRef<std_chrono_year_month>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_pointer();
    let p = p.const_cast();
    let m: Value<std_chrono_month> = Rc::new(RefCell::new(<std_chrono_month>::default()));
    let good: Value<bool> = Rc::new(RefCell::new({
        __make_308(
            LvalueRef::bind(m.as_pointer()),
            LvalueRef::bind((p).clone()),
        )
    }));
    {
        temporary!(__tmp_524: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            temporary!(
                __tmp_524 = Rc::new(RefCell::new({
                    std_chrono___parsed::get_year(
                        LvalueRef::bind((p).clone()),
                        LvalueRef::bind(good.as_pointer()),
                    )
                }))
            );
            operator_div_219(
                LvalueRef::bind(__tmp_524.as_pointer()),
                LvalueRef::bind(m.as_pointer()),
            )
        };
        d.write(__rhs)
    };
    return *good.borrow();
}
pub fn __make_313(
    d: LvalueRef<std_chrono_year_month_day>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_pointer();
    let p = p.const_cast();
    let good: Value<bool> = Rc::new(RefCell::new(true));
    {
        temporary!(__tmp_525: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            let __v: Value<std_chrono_year_month_day> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day::constructor_3(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_525 = Rc::new(RefCell::new({
                        std_chrono___parsed::date(
                            LvalueRef::bind((p).clone()),
                            LvalueRef::bind(good.as_pointer()),
                        )
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        d.write(__rhs)
    };
    return *good.borrow();
}
pub fn __time_of_314(
    p: LvalueRef<Const<std_chrono___parsed>>,
    good: LvalueRef<bool>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let p = p.const_cast();
    let good = good.as_pointer();
    return {
        temporary!(__tmp_528: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_527: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_526: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_530: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_529: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_526,
                std_chrono_duration_long__std_ratio_1__1000__::constructor_4_3(
                    __tmp_526.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_527,
                        std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                            __tmp_527.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_528 = Rc::new(RefCell::new({
                                    std_chrono___parsed::time(
                                        LvalueRef::bind((p).clone()),
                                        LvalueRef::bind((good).clone()),
                                    )
                                }))
                            ))
                        )
                    ))
                )
            );
            temporary!(
                __tmp_529,
                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                    __tmp_529.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_530 = Rc::new(RefCell::new(field!(p, fraction).read() as i64))
                    ))
                )
            );
            operator_add_91(
                LvalueRef::bind(__tmp_526.as_pointer()),
                LvalueRef::bind(__tmp_529.as_pointer()),
            )
        }
    };
}
pub fn __time_of_315(
    p: LvalueRef<Const<std_chrono___parsed>>,
    good: LvalueRef<bool>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let p = p.const_cast();
    let good = good.as_pointer();
    return {
        temporary!(__tmp_532: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_531: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_534: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_533: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_531,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __tmp_531.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_532 = Rc::new(RefCell::new({
                            std_chrono___parsed::time(
                                LvalueRef::bind((p).clone()),
                                LvalueRef::bind((good).clone()),
                            )
                        }))
                    ))
                )
            );
            temporary!(
                __tmp_533,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __tmp_533.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_534 = Rc::new(RefCell::new(field!(p, fraction).read() as i64))
                    ))
                )
            );
            operator_add_89(
                LvalueRef::bind(__tmp_531.as_pointer()),
                LvalueRef::bind(__tmp_533.as_pointer()),
            )
        }
    };
}
pub fn __time_of_316(
    p: LvalueRef<Const<std_chrono___parsed>>,
    good: LvalueRef<bool>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let p = p.const_cast();
    let good = good.as_pointer();
    return {
        temporary!(__tmp_536: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_535: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_538: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_537: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_535,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __tmp_535.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_536 = Rc::new(RefCell::new({
                            std_chrono___parsed::time(
                                LvalueRef::bind((p).clone()),
                                LvalueRef::bind((good).clone()),
                            )
                        }))
                    ))
                )
            );
            temporary!(
                __tmp_537,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __tmp_537.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_538 = Rc::new(RefCell::new(field!(p, fraction).read() as i64))
                    ))
                )
            );
            operator_add_89(
                LvalueRef::bind(__tmp_535.as_pointer()),
                LvalueRef::bind(__tmp_537.as_pointer()),
            )
        }
    };
}
pub fn __time_of_317(
    p: LvalueRef<Const<std_chrono___parsed>>,
    good: LvalueRef<bool>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let p = p.const_cast();
    let good = good.as_pointer();
    return {
        temporary!(__tmp_540: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_539: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_542: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_541: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_539,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __tmp_539.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_540 = Rc::new(RefCell::new({
                            std_chrono___parsed::time(
                                LvalueRef::bind((p).clone()),
                                LvalueRef::bind((good).clone()),
                            )
                        }))
                    ))
                )
            );
            temporary!(
                __tmp_541,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __tmp_541.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_542 = Rc::new(RefCell::new(field!(p, fraction).read() as i64))
                    ))
                )
            );
            operator_add_89(
                LvalueRef::bind(__tmp_539.as_pointer()),
                LvalueRef::bind(__tmp_541.as_pointer()),
            )
        }
    };
}
pub fn __make_318(
    d: LvalueRef<std_chrono_duration_long__std_ratio_60__1__>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_pointer();
    let p = p.const_cast();
    let good: Value<bool> = Rc::new(RefCell::new(
        ({ std_chrono___parsed::has_time(LvalueRef::bind((p).clone())) })
            || ({ field!(p, days).read() } != { (-100000 as i32) as i64 }),
    ));
    let time: Value<std_chrono_duration_long__std_ratio_1__1__> = Rc::new(RefCell::new({
        __time_of_317(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(good.as_pointer()),
        )
    }));
    if { field!(p, days).read() } != { (-100000 as i32) as i64 } {
        {
            temporary!(__tmp_544: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_543: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_543,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                        __tmp_543.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_544,
                            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                                __tmp_544.as_pointer(),
                                LvalueRef::bind(field_ptr!(p, days))
                            )
                        ))
                    )
                );
                std_chrono_duration_long__std_ratio_1__1__::operator_add_assign(
                    LvalueRef::bind(time.as_pointer()),
                    LvalueRef::bind(__tmp_543.as_pointer()),
                )
            }
        };
    }
    let __rhs = { duration_cast_78(LvalueRef::bind(time.as_pointer())) };
    d.write(__rhs);
    return *good.borrow();
}
pub fn __make_319(
    d: LvalueRef<std_chrono_duration_long__std_ratio_1__1__>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_pointer();
    let p = p.const_cast();
    let good: Value<bool> = Rc::new(RefCell::new(
        ({ std_chrono___parsed::has_time(LvalueRef::bind((p).clone())) })
            || ({ field!(p, days).read() } != { (-100000 as i32) as i64 }),
    ));
    let time: Value<std_chrono_duration_long__std_ratio_1__1__> = Rc::new(RefCell::new({
        __time_of_315(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(good.as_pointer()),
        )
    }));
    if { field!(p, days).read() } != { (-100000 as i32) as i64 } {
        {
            temporary!(__tmp_546: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_545: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_545,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                        __tmp_545.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_546,
                            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                                __tmp_546.as_pointer(),
                                LvalueRef::bind(field_ptr!(p, days))
                            )
                        ))
                    )
                );
                std_chrono_duration_long__std_ratio_1__1__::operator_add_assign(
                    LvalueRef::bind(time.as_pointer()),
                    LvalueRef::bind(__tmp_545.as_pointer()),
                )
            }
        };
    }
    let __rhs = { duration_cast_80(LvalueRef::bind(time.as_pointer())) };
    d.write(__rhs);
    return *good.borrow();
}
pub fn __make_320(
    d: LvalueRef<std_chrono_duration_long__std_ratio_1__1000__>,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let d = d.as_pointer();
    let p = p.const_cast();
    let good: Value<bool> = Rc::new(RefCell::new(
        ({ std_chrono___parsed::has_time(LvalueRef::bind((p).clone())) })
            || ({ field!(p, days).read() } != { (-100000 as i32) as i64 }),
    ));
    let time: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new({
        __time_of_314(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(good.as_pointer()),
        )
    }));
    if { field!(p, days).read() } != { (-100000 as i32) as i64 } {
        {
            temporary!(__tmp_548: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_547: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_547,
                    std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                        __tmp_547.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_548,
                            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                                __tmp_548.as_pointer(),
                                LvalueRef::bind(field_ptr!(p, days))
                            )
                        ))
                    )
                );
                std_chrono_duration_long__std_ratio_1__1000__::operator_add_assign(
                    LvalueRef::bind(time.as_pointer()),
                    LvalueRef::bind(__tmp_547.as_pointer()),
                )
            }
        };
    }
    let __rhs = { duration_cast_81(LvalueRef::bind(time.as_pointer())) };
    d.write(__rhs);
    return *good.borrow();
}
pub fn __make_321(
    t: LvalueRef<
        std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___,
    >,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let t = t.as_pointer();
    let p = p.const_cast();
    let good: Value<bool> = Rc::new(RefCell::new(true));
    let date : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(  { std_chrono___parsed::date ( LvalueRef::bind((p ).clone()) , LvalueRef ::bind ( good .as_pointer() ) , ) }   )) ;
    let time: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new({
        __time_of_314(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(good.as_pointer()),
        )
    }));
    if field!(p, second).read() == 60 {
        (*good.borrow_mut()) = false;
    }
    {
        temporary!(__tmp_551: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_550: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_549: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            temporary!(
                __tmp_549 = Rc::new(RefCell::new({
                    temporary!(__tmp_550, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__tmp_550.as_pointer(), LvalueRef::bind(temporary!(__tmp_551 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(date .as_pointer() ) , ) }   ))) )) );
                    operator_add_117(
                        LvalueRef::bind(__tmp_550.as_pointer()),
                        LvalueRef::bind(time.as_pointer()),
                    )
                }))
            );
            time_point_cast_113(LvalueRef::bind(__tmp_549.as_pointer()))
        };
        t.write(__rhs)
    };
    return *good.borrow();
}
pub fn __make_322(
    t: LvalueRef<
        std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
    >,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let t = t.as_pointer();
    let p = p.const_cast();
    let good: Value<bool> = Rc::new(RefCell::new(true));
    let date : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(  { std_chrono___parsed::date ( LvalueRef::bind((p ).clone()) , LvalueRef ::bind ( good .as_pointer() ) , ) }   )) ;
    let time: Value<std_chrono_duration_long__std_ratio_1__1__> = Rc::new(RefCell::new({
        __time_of_315(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(good.as_pointer()),
        )
    }));
    if field!(p, second).read() == 60 {
        (*good.borrow_mut()) = false;
    }
    {
        temporary!(__tmp_554: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_553: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_552: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            temporary!(
                __tmp_552 = Rc::new(RefCell::new({
                    temporary!(__tmp_553, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__tmp_553.as_pointer(), LvalueRef::bind(temporary!(__tmp_554 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(date .as_pointer() ) , ) }   ))) )) );
                    operator_add_118(
                        LvalueRef::bind(__tmp_553.as_pointer()),
                        LvalueRef::bind(time.as_pointer()),
                    )
                }))
            );
            time_point_cast_114(LvalueRef::bind(__tmp_552.as_pointer()))
        };
        t.write(__rhs)
    };
    return *good.borrow();
}
pub fn __make_323(
    t: LvalueRef<
        std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___,
    >,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let t = t.as_pointer();
    let p = p.const_cast();
    let good: Value<bool> = Rc::new(RefCell::new(true));
    let date : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(  { std_chrono___parsed::date ( LvalueRef::bind((p ).clone()) , LvalueRef ::bind ( good .as_pointer() ) , ) }   )) ;
    let time: Value<std_chrono_duration_long__std_ratio_1__1__> = Rc::new(RefCell::new({
        __time_of_316(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(good.as_pointer()),
        )
    }));
    if field!(p, second).read() == 60 {
        (*good.borrow_mut()) = false;
    }
    {
        temporary!(__tmp_557: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_556: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_555: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            temporary!(
                __tmp_555 = Rc::new(RefCell::new({
                    temporary!(__tmp_556, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__tmp_556.as_pointer(), LvalueRef::bind(temporary!(__tmp_557 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(date .as_pointer() ) , ) }   ))) )) );
                    operator_add_118(
                        LvalueRef::bind(__tmp_556.as_pointer()),
                        LvalueRef::bind(time.as_pointer()),
                    )
                }))
            );
            time_point_cast_115(LvalueRef::bind(__tmp_555.as_pointer()))
        };
        t.write(__rhs)
    };
    return *good.borrow();
}
pub fn __make_324(
    t: LvalueRef<
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    >,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let t = t.as_pointer();
    let p = p.const_cast();
    object!(local, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::constructor_1());
    if !({
        __make_322(
            LvalueRef::bind(local.as_pointer()),
            LvalueRef::bind((p).clone()),
        )
    }) {
        return false;
    }
    {
        temporary!(__tmp_558: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_558 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(local .as_pointer() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        t.write(__rhs)
    };
    if { field!(p, offset).read() } != { -100000 as i32 } {
        {
            temporary!(__tmp_560: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_559: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_559 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_560,
                            std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                                __tmp_560.as_pointer(),
                                LvalueRef::bind(field_ptr!(p, offset))
                            )
                        );
                        duration_cast_71(LvalueRef::bind(__tmp_560.as_pointer()))
                    }))
                );
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ :: operator_sub_assign ( LvalueRef::bind((t ).clone()) , LvalueRef ::bind ( __tmp_559.as_pointer() ) , )
            }
        };
    }
    return true;
}
pub fn __make_325(
    t: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let t = t.as_pointer();
    let p = p.const_cast();
    object!(local, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___::constructor_1());
    if !({
        __make_321(
            LvalueRef::bind(local.as_pointer()),
            LvalueRef::bind((p).clone()),
        )
    }) {
        return false;
    }
    {
        temporary!(__tmp_561: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_561 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1000___::time_since_epoch ( LvalueRef::bind(local .as_pointer() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        t.write(__rhs)
    };
    if { field!(p, offset).read() } != { -100000 as i32 } {
        {
            temporary!(__tmp_563: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_562: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_562 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_563,
                            std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                                __tmp_563.as_pointer(),
                                LvalueRef::bind(field_ptr!(p, offset))
                            )
                        );
                        duration_cast_70(LvalueRef::bind(__tmp_563.as_pointer()))
                    }))
                );
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ :: operator_sub_assign ( LvalueRef::bind((t ).clone()) , LvalueRef ::bind ( __tmp_562.as_pointer() ) , )
            }
        };
    }
    return true;
}
pub fn __make_326(
    t: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >,
    p: LvalueRef<Const<std_chrono___parsed>>,
) -> bool {
    let t = t.as_pointer();
    let p = p.const_cast();
    object!(local, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_1());
    if !({
        __make_323(
            LvalueRef::bind(local.as_pointer()),
            LvalueRef::bind((p).clone()),
        )
    }) {
        return false;
    }
    {
        temporary!(__tmp_564: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_564 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(local .as_pointer() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        t.write(__rhs)
    };
    if { field!(p, offset).read() } != { -100000 as i32 } {
        {
            temporary!(__tmp_566: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_565: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_565 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_566,
                            std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                                __tmp_566.as_pointer(),
                                LvalueRef::bind(field_ptr!(p, offset))
                            )
                        );
                        duration_cast_86(LvalueRef::bind(__tmp_566.as_pointer()))
                    }))
                );
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ :: operator_sub_assign ( LvalueRef::bind((t ).clone()) , LvalueRef ::bind ( __tmp_565.as_pointer() ) , )
            }
        };
    }
    return true;
}
thread_local!(
    pub static value_327: Value<u32> = Rc::new(RefCell::new(3 as u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono___fraction_width_std_chrono_duration_long__std_ratio_1__1000___ {}
thread_local!(
    pub static value_328: Value<u32> = Rc::new(RefCell::new(0 as u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono___fraction_width_std_chrono_duration_long__std_ratio_1__1___ {}
thread_local!(
    pub static value_329: Value<u32> = Rc::new(RefCell::new(0 as u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono___fraction_width_std_chrono_duration_long__std_ratio_86400__1___ {}
thread_local!(
    pub static value_330: Value<u32> = Rc::new(RefCell::new(0_u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono___fraction_width_std_chrono_year_month_day_ {}
thread_local!(
    pub static value_331: Value<u32> = Rc::new(RefCell::new(0_u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono___fraction_width_std_chrono_year_month_ {}
thread_local!(
    pub static value_332: Value<u32> = Rc::new(RefCell::new(0_u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono___fraction_width_std_chrono_month_day_ {}
thread_local!(
    pub static value_333: Value<u32> = Rc::new(RefCell::new(0_u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono___fraction_width_std_chrono_month_ {}
thread_local!(
    pub static value_334: Value<u32> = Rc::new(RefCell::new(0_u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono___fraction_width_std_chrono_weekday_ {}
thread_local!(
    pub static value_335: Value<u32> = Rc::new(RefCell::new(0_u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono___fraction_width_std_chrono_year_ {}
thread_local!(
    pub static value_336: Value<u32> = Rc::new(RefCell::new(0_u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono___fraction_width_std_chrono_day_ {}
thread_local!(
    pub static value_337: Value<u32> = Rc::new(RefCell::new(0 as u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono___fraction_width_std_chrono_duration_long__std_ratio_60__1___ {}
pub fn from_stream_338(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_duration_long__std_ratio_60__1__>,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                0 as u32
            )
        );
        let result: Value<std_chrono_duration_long__std_ratio_60__1__> = Rc::new(RefCell::new(
            <std_chrono_duration_long__std_ratio_60__1__>::default(),
        ));
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_318(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_339(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                3 as u32
            )
        );
        object!(result, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___::constructor_1());
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_325(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_340(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<
        std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___,
    >,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                0 as u32
            )
        );
        object!(result, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::constructor_1());
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_322(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_341(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                0 as u32
            )
        );
        object!(result, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_1());
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_326(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_342(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_year_month_day>,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                0 as u32
            )
        );
        let result: Value<std_chrono_year_month_day> =
            Rc::new(RefCell::new(<std_chrono_year_month_day>::default()));
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_313(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_343(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_year_month>,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                0 as u32
            )
        );
        let result: Value<std_chrono_year_month> =
            Rc::new(RefCell::new(<std_chrono_year_month>::default()));
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_312(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_344(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_month_day>,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                0 as u32
            )
        );
        let result: Value<std_chrono_month_day> =
            Rc::new(RefCell::new(<std_chrono_month_day>::default()));
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_311(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_345(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_month>,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                0 as u32
            )
        );
        let result: Value<std_chrono_month> = Rc::new(RefCell::new(<std_chrono_month>::default()));
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_308(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_346(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_weekday>,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                0 as u32
            )
        );
        let result: Value<std_chrono_weekday> =
            Rc::new(RefCell::new(<std_chrono_weekday>::default()));
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_310(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_347(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_year>,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                0 as u32
            )
        );
        let result: Value<std_chrono_year> = Rc::new(RefCell::new(<std_chrono_year>::default()));
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_309(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_348(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_day>,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                0 as u32
            )
        );
        let result: Value<std_chrono_day> = Rc::new(RefCell::new(<std_chrono_day>::default()));
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_307(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_349(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_duration_long__std_ratio_1__1__>,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                0 as u32
            )
        );
        let result: Value<std_chrono_duration_long__std_ratio_1__1__> = Rc::new(RefCell::new(
            <std_chrono_duration_long__std_ratio_1__1__>::default(),
        ));
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_319(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_350(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_duration_long__std_ratio_1__1000__>,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                3 as u32
            )
        );
        let result: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new(
            <std_chrono_duration_long__std_ratio_1__1000__>::default(),
        ));
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_320(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn from_stream_351(
    in_: LvalueRef<Stream>,
    mut format: Ptr<i8>,
    value: LvalueRef<
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    >,
    mut name: Ptr<Vec<i8>>,
    mut offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let value = value.as_pointer();
    if !((*in_.upgrade().deref()).is_good()) {
        in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    } else {
        let parsed: Value<std_chrono___parsed> =
            Rc::new(RefCell::new(<std_chrono___parsed>::default()));
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        object!(
            reader,
            std_chrono___time_reader_char__std_char_traits_char__::constructor_1(
                LvalueRef::bind((in_).clone()),
                LvalueRef::bind(parsed.as_pointer()),
                LvalueRef::bind(zone.as_pointer()),
                0 as u32
            )
        );
        object!(result, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_1());
        if ({
            std_chrono___time_reader_char__std_char_traits_char__::read(
                LvalueRef::bind(reader.as_pointer()),
                (format).clone(),
            )
        }) && ({
            __make_324(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(parsed.as_pointer()),
            )
        }) {
            value.write({ *result.borrow() });
            if !(name).is_null() {
                {
                    name.write({ (*zone.borrow()).clone() });
                };
            }
            if (!(offset).is_null()) && ({ (*parsed.borrow()).offset } != (-100000 as i32)) {
                let __rhs = {
                    let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(parsed.as_pointer(), offset)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                offset.write(__rhs);
            }
        } else {
            in_.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn operator_shr_352(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_351(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____
{
    #[offset(0)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    >,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<Vec<i8>>,
    #[offset(24)]
    #[byte_size(8)]
    pub offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
}
pub fn operator_shr_353(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_338(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___
{
    #[offset(0)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<Vec<i8>>,
    #[offset(24)]
    #[byte_size(8)]
    pub offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
}
pub fn operator_shr_354(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000____ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_339(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000____ { #[offset(0)] #[byte_size(8)] pub format : Ptr< i8 > , #[offset(8)] #[byte_size(8)] pub value : Ptr< std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ > , #[offset(16)] #[byte_size(8)] pub name : Ptr< Vec<i8> > , #[offset(24)] #[byte_size(8)] pub offset : Ptr< std_chrono_duration_long__std_ratio_60__1__ > , }
pub fn operator_shr_355(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1____ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_340(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1____
{
    #[offset(0)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub value:
        Ptr<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___>,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<Vec<i8>>,
    #[offset(24)]
    #[byte_size(8)]
    pub offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
}
pub fn operator_shr_356(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_341(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____ { #[offset(0)] #[byte_size(8)] pub format : Ptr< i8 > , #[offset(8)] #[byte_size(8)] pub value : Ptr< std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > , #[offset(16)] #[byte_size(8)] pub name : Ptr< Vec<i8> > , #[offset(24)] #[byte_size(8)] pub offset : Ptr< std_chrono_duration_long__std_ratio_60__1__ > , }
pub fn operator_shr_357(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<
        Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_day_>,
    >,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_342(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_day_ {
    #[offset(0)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<std_chrono_year_month_day>,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<Vec<i8>>,
    #[offset(24)]
    #[byte_size(8)]
    pub offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
}
pub fn operator_shr_358(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<
        Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_>,
    >,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_343(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_ {
    #[offset(0)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<std_chrono_year_month>,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<Vec<i8>>,
    #[offset(24)]
    #[byte_size(8)]
    pub offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
}
pub fn operator_shr_359(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<
        Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_day_>,
    >,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_344(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_day_ {
    #[offset(0)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<std_chrono_month_day>,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<Vec<i8>>,
    #[offset(24)]
    #[byte_size(8)]
    pub offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
}
pub fn operator_shr_360(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<
        Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_>,
    >,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_345(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_ {
    #[offset(0)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<std_chrono_month>,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<Vec<i8>>,
    #[offset(24)]
    #[byte_size(8)]
    pub offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
}
pub fn operator_shr_361(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<
        Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_weekday_>,
    >,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_346(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_weekday_ {
    #[offset(0)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<std_chrono_weekday>,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<Vec<i8>>,
    #[offset(24)]
    #[byte_size(8)]
    pub offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
}
pub fn operator_shr_362(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<
        Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_>,
    >,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_347(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_ {
    #[offset(0)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<std_chrono_year>,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<Vec<i8>>,
    #[offset(24)]
    #[byte_size(8)]
    pub offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
}
pub fn operator_shr_363(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_day_>>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_348(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_day_ {
    #[offset(0)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<std_chrono_day>,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<Vec<i8>>,
    #[offset(24)]
    #[byte_size(8)]
    pub offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
}
pub fn operator_shr_364(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1___ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_349(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1___
{
    #[offset(0)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<std_chrono_duration_long__std_ratio_1__1__>,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<Vec<i8>>,
    #[offset(24)]
    #[byte_size(8)]
    pub offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
}
pub fn operator_shr_365(
    in_: LvalueRef<Stream>,
    parser: LvalueRef<Const<std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1000___ >>,
) -> LvalueRef<Stream> {
    let in_ = in_.as_pointer();
    let parser = parser.const_cast();
    return LvalueRef::bind(
        ({
            from_stream_350(
                LvalueRef::bind((in_).clone()),
                field!(parser, format).cloned(),
                LvalueRef::bind(field!(parser, value).cloned()),
                field!(parser, name).cloned(),
                field!(parser, offset).cloned(),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1000___
{
    #[offset(0)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<std_chrono_duration_long__std_ratio_1__1000__>,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<Vec<i8>>,
    #[offset(24)]
    #[byte_size(8)]
    pub offset: Ptr<std_chrono_duration_long__std_ratio_60__1__>,
}pub fn parse_366 ( mut format : Ptr< i8 > , value: LvalueRef<std_chrono_duration_long__std_ratio_60__1__ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___{
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___ { format : (format ).clone() , value : (  value   ).clone() , name : Ptr::<Vec<i8>>::null() , offset : Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null() , } ;
}pub fn parse_367 ( mut format : Ptr< i8 > , value: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____{
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____ { format : (format ).clone() , value : (  value   ).clone() , name : Ptr::<Vec<i8>>::null() , offset : Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null() , } ;
}pub fn parse_368 ( mut format : Ptr< i8 > , value: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000____{
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000____ { format : (format ).clone() , value : (  value   ).clone() , name : Ptr::<Vec<i8>>::null() , offset : Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null() , } ;
}pub fn parse_369 ( mut format : Ptr< i8 > , value: LvalueRef<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1____{
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1____ { format : (format ).clone() , value : (  value   ).clone() , name : Ptr::<Vec<i8>>::null() , offset : Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null() , } ;
}pub fn parse_370 ( mut format : Ptr< i8 > , value: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____{
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____ { format : (format ).clone() , value : (  value   ).clone() , name : Ptr::<Vec<i8>>::null() , offset : Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null() , } ;
}
pub fn parse_371(
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_year_month_day>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_day_ {
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_day_ {
        format: (format).clone(),
        value: (value).clone(),
        name: Ptr::<Vec<i8>>::null(),
        offset: Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null(),
    };
}
pub fn parse_372(
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_year_month>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_ {
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_ {
        format: (format).clone(),
        value: (value).clone(),
        name: Ptr::<Vec<i8>>::null(),
        offset: Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null(),
    };
}
pub fn parse_373(
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_month_day>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_day_ {
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_day_ {
        format: (format).clone(),
        value: (value).clone(),
        name: Ptr::<Vec<i8>>::null(),
        offset: Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null(),
    };
}
pub fn parse_374(
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_month>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_ {
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_ {
        format: (format).clone(),
        value: (value).clone(),
        name: Ptr::<Vec<i8>>::null(),
        offset: Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null(),
    };
}
pub fn parse_375(
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_weekday>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_weekday_ {
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_weekday_ {
        format: (format).clone(),
        value: (value).clone(),
        name: Ptr::<Vec<i8>>::null(),
        offset: Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null(),
    };
}
pub fn parse_376(
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_year>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_ {
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_ {
        format: (format).clone(),
        value: (value).clone(),
        name: Ptr::<Vec<i8>>::null(),
        offset: Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null(),
    };
}
pub fn parse_377(
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_day>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_day_ {
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_day_ {
        format: (format).clone(),
        value: (value).clone(),
        name: Ptr::<Vec<i8>>::null(),
        offset: Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null(),
    };
}
pub fn parse_378(
    mut format: Ptr<i8>,
    value: LvalueRef<std_chrono_duration_long__std_ratio_1__1__>,
) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1___
{
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1___ { format : (format ).clone() , value : (  value   ).clone() , name : Ptr::<Vec<i8>>::null() , offset : Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null() , } ;
}pub fn parse_379 ( mut format : Ptr< i8 > , value: LvalueRef<std_chrono_duration_long__std_ratio_1__1000__ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1000___{
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1000___ { format : (format ).clone() , value : (  value   ).clone() , name : Ptr::<Vec<i8>>::null() , offset : Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null() , } ;
}pub fn parse_380 ( format: LvalueRef<Const<Vec<i8> >>, value: LvalueRef<std_chrono_duration_long__std_ratio_60__1__ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___{
    let format = format.const_cast();
    let value = value.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___ { format : (format .decay()) , value : (  value   ).clone() , name : Ptr::<Vec<i8>>::null() , offset : Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null() , } ;
}pub fn parse_381 ( mut format : Ptr< i8 > , value: LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >, name: LvalueRef<Vec<i8> >, offset: LvalueRef<std_chrono_duration_long__std_ratio_60__1__ >, ) -> std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____{
    let value = value.as_pointer();
    let name = name.as_pointer();
    let offset = offset.as_pointer();
    return std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____ { format : (format ).clone() , value : (  value   ).clone() , name : (  name   ).clone() , offset : (  offset   ).clone() , } ;
}
pub fn read_382(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_567: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_567 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    object!(value, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_1());
    {
        temporary!(__tmp_568: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_568 = Rc::new(RefCell::new({
                    parse_367((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_352(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_568.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_291(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_569,) => {
                __tmp_569.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_383(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_570: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_570 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    object!(value, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000___::constructor_1());
    {
        temporary!(__tmp_571: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_571 = Rc::new(RefCell::new({
                    parse_368((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_354(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_571.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_293(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_572,) => {
                __tmp_572.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_384(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_573: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_573 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    object!(value, std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1___::constructor_1());
    {
        temporary!(__tmp_574: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_1__1____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_574 = Rc::new(RefCell::new({
                    parse_369((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_355(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_574.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_294(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_575,) => {
                __tmp_575.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_385(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_576: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_576 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    object!(value, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_1());
    {
        temporary!(__tmp_577: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_577 = Rc::new(RefCell::new({
                    parse_370((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_356(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_577.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_295(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_578,) => {
                __tmp_578.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_386(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_579: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_579 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let value: Value<std_chrono_year_month_day> =
        Rc::new(RefCell::new(<std_chrono_year_month_day>::default()));
    {
        temporary!(__tmp_580: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_day_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_580 = Rc::new(RefCell::new({
                    parse_371((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_357(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_580.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_296(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_581,) => {
                __tmp_581.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_387(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_582: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_582 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let value: Value<std_chrono_year_month> =
        Rc::new(RefCell::new(<std_chrono_year_month>::default()));
    {
        temporary!(__tmp_583: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_month_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_583 = Rc::new(RefCell::new({
                    parse_372((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_358(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_583.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_297(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_584,) => {
                __tmp_584.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_388(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_585: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_585 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let value: Value<std_chrono_month_day> =
        Rc::new(RefCell::new(<std_chrono_month_day>::default()));
    {
        temporary!(__tmp_586: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_day_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_586 = Rc::new(RefCell::new({
                    parse_373((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_359(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_586.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_298(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_587,) => {
                __tmp_587.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_389(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_588: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_588 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let value: Value<std_chrono_month> = Rc::new(RefCell::new(<std_chrono_month>::default()));
    {
        temporary!(__tmp_589: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_month_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_589 = Rc::new(RefCell::new({
                    parse_374((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_360(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_589.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_299(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_590,) => {
                __tmp_590.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_390(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_591: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_591 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let value: Value<std_chrono_weekday> = Rc::new(RefCell::new(<std_chrono_weekday>::default()));
    {
        temporary!(__tmp_592: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_weekday_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_592 = Rc::new(RefCell::new({
                    parse_375((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_361(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_592.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_300(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_593,) => {
                __tmp_593.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_391(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_594: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_594 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let value: Value<std_chrono_year> = Rc::new(RefCell::new(<std_chrono_year>::default()));
    {
        temporary!(__tmp_595: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_year_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_595 = Rc::new(RefCell::new({
                    parse_376((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_362(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_595.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_301(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_596,) => {
                __tmp_596.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_392(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_597: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_597 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let value: Value<std_chrono_day> = Rc::new(RefCell::new(<std_chrono_day>::default()));
    {
        temporary!(__tmp_598: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_day_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_598 = Rc::new(RefCell::new({
                    parse_377((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_363(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_598.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_302(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_599,) => {
                __tmp_599.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_393(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_600: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_600 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let value: Value<std_chrono_duration_long__std_ratio_1__1__> = Rc::new(RefCell::new(
        <std_chrono_duration_long__std_ratio_1__1__>::default(),
    ));
    {
        temporary!(__tmp_601: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_601 = Rc::new(RefCell::new({
                    parse_378((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_364(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_601.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_289(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_602,) => {
                __tmp_602.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_394(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_603: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_603 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let value: Value<std_chrono_duration_long__std_ratio_60__1__> = Rc::new(RefCell::new(
        <std_chrono_duration_long__std_ratio_60__1__>::default(),
    ));
    {
        temporary!(__tmp_604: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_604 = Rc::new(RefCell::new({
                    parse_366((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_353(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_604.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_288(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_605,) => {
                __tmp_605.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn read_395(mut format: Ptr<i8>, mut text: Ptr<i8>) {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_606: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_606 = Rc::new(RefCell::new({
                let mut __bytes = (text).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let value: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new(
        <std_chrono_duration_long__std_ratio_1__1000__>::default(),
    ));
    {
        temporary!(__tmp_607: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_1__1000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_607 = Rc::new(RefCell::new({
                    parse_379((format).clone(), LvalueRef::bind(value.as_pointer()))
                }))
            );
            operator_shr_365(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_607.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(format)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" of \'")))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(text)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\': ")))
            });
        }
    };
    if (*in_.borrow()).is_failed() {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"fail\n")))
            });
        };
    } else {
        match (({
            operator_shl_290(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(value.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_608,) => {
                __tmp_608.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        read_382(
            Ptr::<i8>::from_string_literal(b"%F %T"),
            Ptr::<i8>::from_string_literal(b"2024-02-29 13:14:15"),
        )
    };
    {
        read_382(
            Ptr::<i8>::from_string_literal(b"%F %T %z"),
            Ptr::<i8>::from_string_literal(b"2024-02-29 13:14:15 +0530"),
        )
    };
    {
        read_382(
            Ptr::<i8>::from_string_literal(b"%F"),
            Ptr::<i8>::from_string_literal(b"2024-01-01"),
        )
    };
    {
        read_383(
            Ptr::<i8>::from_string_literal(b"%Y/%m/%d %H:%M:%S"),
            Ptr::<i8>::from_string_literal(b"2024/02/29 13:14:15.678"),
        )
    };
    {
        read_384(
            Ptr::<i8>::from_string_literal(b"%F %R"),
            Ptr::<i8>::from_string_literal(b"2024-02-29 13:14"),
        )
    };
    {
        read_385(
            Ptr::<i8>::from_string_literal(b"%d %b %Y"),
            Ptr::<i8>::from_string_literal(b"7 Mar 1999"),
        )
    };
    {
        read_385(
            Ptr::<i8>::from_string_literal(b"%A, %B %d, %Y"),
            Ptr::<i8>::from_string_literal(b"Monday, march 08, 1999"),
        )
    };
    {
        read_385(
            Ptr::<i8>::from_string_literal(b"%F"),
            Ptr::<i8>::from_string_literal(b"2023-02-29"),
        )
    };
    {
        read_386(
            Ptr::<i8>::from_string_literal(b"%D"),
            Ptr::<i8>::from_string_literal(b"12/31/99"),
        )
    };
    {
        read_386(
            Ptr::<i8>::from_string_literal(b"%Y-%j"),
            Ptr::<i8>::from_string_literal(b"2024-060"),
        )
    };
    {
        read_386(
            Ptr::<i8>::from_string_literal(b"%G-W%V-%u"),
            Ptr::<i8>::from_string_literal(b"2020-W53-7"),
        )
    };
    {
        read_386(
            Ptr::<i8>::from_string_literal(b"%F"),
            Ptr::<i8>::from_string_literal(b"2024-13-01"),
        )
    };
    {
        read_386(
            Ptr::<i8>::from_string_literal(b"%F"),
            Ptr::<i8>::from_string_literal(b"2024-1-1"),
        )
    };
    {
        read_387(
            Ptr::<i8>::from_string_literal(b"%Y %b"),
            Ptr::<i8>::from_string_literal(b"2024 feb"),
        )
    };
    {
        read_388(
            Ptr::<i8>::from_string_literal(b"%m-%d"),
            Ptr::<i8>::from_string_literal(b"02-29"),
        )
    };
    {
        read_389(
            Ptr::<i8>::from_string_literal(b"%B"),
            Ptr::<i8>::from_string_literal(b"september"),
        )
    };
    {
        read_390(
            Ptr::<i8>::from_string_literal(b"%a"),
            Ptr::<i8>::from_string_literal(b"wed"),
        )
    };
    {
        read_391(
            Ptr::<i8>::from_string_literal(b"%y"),
            Ptr::<i8>::from_string_literal(b"70"),
        )
    };
    {
        read_392(
            Ptr::<i8>::from_string_literal(b"%d"),
            Ptr::<i8>::from_string_literal(b"31"),
        )
    };
    {
        read_393(
            Ptr::<i8>::from_string_literal(b"%H:%M:%S"),
            Ptr::<i8>::from_string_literal(b"01:02:03"),
        )
    };
    {
        read_394(
            Ptr::<i8>::from_string_literal(b"%H:%M"),
            Ptr::<i8>::from_string_literal(b"100:02"),
        )
    };
    {
        read_395(
            Ptr::<i8>::from_string_literal(b"%S"),
            Ptr::<i8>::from_string_literal(b"5.25"),
        )
    };
    {
        read_393(
            Ptr::<i8>::from_string_literal(b"%I:%M:%S %p"),
            Ptr::<i8>::from_string_literal(b"12:00:01 AM"),
        )
    };
    {
        read_393(
            Ptr::<i8>::from_string_literal(b"%I:%M %p"),
            Ptr::<i8>::from_string_literal(b"11:59 pm"),
        )
    };
    {
        let in_: Value<Stream> = Rc::new(RefCell::new({
            temporary!(__tmp_609: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (temporary!(
                __tmp_609 = Rc::new(RefCell::new({
                    let mut __bytes =
                        (Ptr::<i8>::from_string_literal(b"2024-01-02T03:04:05 +02:30 EET rest"))
                            .to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ))
            .with_mut(|__b0| {
                Stream::from_bytes(
                    string_bytes(&std::mem::replace(__b0, vec![0])),
                    (Stream::IN) | Stream::IN,
                )
            })
        }));
        let _dtor_in_ = DestroyGuard::new(&in_);
        object!(time, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_1());
        let zone: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_zone = DestroyGuard::new(&zone);
        let rest: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_rest = DestroyGuard::new(&rest);
        let offset: Value<std_chrono_duration_long__std_ratio_60__1__> = Rc::new(RefCell::new(
            <std_chrono_duration_long__std_ratio_60__1__>::default(),
        ));
        {
            temporary!(__tmp_611: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (({
                temporary!(
                    __tmp_611 = Rc::new(RefCell::new({
                        parse_381(
                            Ptr::<i8>::from_string_literal(b"%FT%T %Ez %Z"),
                            LvalueRef::bind(time.as_pointer()),
                            LvalueRef::bind(zone.as_pointer()),
                            LvalueRef::bind(offset.as_pointer()),
                        )
                    }))
                );
                operator_shr_352(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(__tmp_611.as_pointer()),
                )
            })
            .as_pointer(),)
            {
                (__tmp_610,) => {
                    __tmp_610
                        .with_mut(|__v: &mut Stream| __v.extract_string(&mut (*rest.borrow_mut())));
                }
            }
        };
        match (
            match (
                match (({
                    operator_shl_288(
                        LvalueRef::bind({
                            match (
                                match (
                                    match (({
                                        operator_shl_291(
                                            LvalueRef::bind(libcc2rs::cout()),
                                            LvalueRef::bind(time.as_pointer()),
                                        )
                                    })
                                    .as_pointer(),)
                                    {
                                        (__tmp_617,) => {
                                            __tmp_617
                                                .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                            (__tmp_617).clone()
                                        }
                                    },
                                    { (*zone.borrow()).clone() },
                                ) {
                                    (__tmp_616, mut __tmp_618) => {
                                        __tmp_616.with_mut(|__v: &mut Stream| {
                                            __v.put_str(&string_bytes(&__tmp_618))
                                        });
                                        (__tmp_616).clone()
                                    }
                                },
                            ) {
                                (__tmp_615,) => {
                                    __tmp_615.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                    (__tmp_615).clone()
                                }
                            }
                        }),
                        LvalueRef::bind(offset.as_pointer()),
                    )
                })
                .as_pointer(),)
                {
                    (__tmp_614,) => {
                        __tmp_614.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                        (__tmp_614).clone()
                    }
                },
                { (*rest.borrow()).clone() },
            ) {
                (__tmp_613, mut __tmp_619) => {
                    __tmp_613.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_619)));
                    (__tmp_613).clone()
                }
            },
        ) {
            (__tmp_612,) => {
                __tmp_612.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
    {
        let in_: Value<Stream> = Rc::new(RefCell::new({
            temporary!(__tmp_620: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (temporary!(
                __tmp_620 = Rc::new(RefCell::new({
                    let mut __bytes =
                        (Ptr::<i8>::from_string_literal(b"10:20,11:30;")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ))
            .with_mut(|__b0| {
                Stream::from_bytes(
                    string_bytes(&std::mem::replace(__b0, vec![0])),
                    (Stream::IN) | Stream::IN,
                )
            })
        }));
        let _dtor_in_ = DestroyGuard::new(&in_);
        let a: Value<std_chrono_duration_long__std_ratio_60__1__> = Rc::new(RefCell::new(
            <std_chrono_duration_long__std_ratio_60__1__>::default(),
        ));
        let b: Value<std_chrono_duration_long__std_ratio_60__1__> = Rc::new(RefCell::new(
            <std_chrono_duration_long__std_ratio_60__1__>::default(),
        ));
        let mut comma: i8 = 0_i8;
        {
            temporary!(__tmp_622: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_624: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_623: Value<std_chrono___time_parser_char__std_char_traits_char___std_chrono_duration_long__std_ratio_60__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let _in_: Ptr<Stream> = match (({
                    temporary!(
                        __tmp_622 = Rc::new(RefCell::new({
                            parse_366(
                                Ptr::<i8>::from_string_literal(b"%H:%M"),
                                LvalueRef::bind(a.as_pointer()),
                            )
                        }))
                    );
                    operator_shr_353(
                        LvalueRef::bind(in_.as_pointer()),
                        LvalueRef::bind(__tmp_622.as_pointer()),
                    )
                })
                .as_pointer(),)
                {
                    (__tmp_621,) => {
                        __tmp_621.with_mut(|__v: &mut Stream| __v.extract(&mut comma));
                        (__tmp_621).clone()
                    }
                };
                temporary!(
                    __tmp_623 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_624 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"%H:%M")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        parse_380(
                            LvalueRef::bind(__tmp_624.as_pointer()),
                            LvalueRef::bind(b.as_pointer()),
                        )
                    }))
                );
                operator_shr_353(
                    LvalueRef::bind(_in_),
                    LvalueRef::bind(__tmp_623.as_pointer()),
                )
            }
        };
        match (
            match (
                match (({
                    operator_shl_288(
                        LvalueRef::bind(
                            match (({
                                operator_shl_288(
                                    LvalueRef::bind(libcc2rs::cout()),
                                    LvalueRef::bind(a.as_pointer()),
                                )
                            })
                            .as_pointer(),)
                            {
                                (__tmp_628,) => {
                                    __tmp_628.with_mut(|__v: &mut Stream| __v.put(comma));
                                    (__tmp_628).clone()
                                }
                            },
                        ),
                        LvalueRef::bind(b.as_pointer()),
                    )
                })
                .as_pointer(),)
                {
                    (__tmp_627,) => {
                        __tmp_627.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                        (__tmp_627).clone()
                    }
                },
                { (*in_.borrow()).is_good() },
            ) {
                (__tmp_626, mut __tmp_629) => {
                    __tmp_626.with_mut(|__v: &mut Stream| __v.put(__tmp_629));
                    (__tmp_626).clone()
                }
            },
        ) {
            (__tmp_625,) => {
                __tmp_625.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
        {
            from_stream_338(
                LvalueRef::bind(in_.as_pointer()),
                Ptr::<i8>::from_string_literal(b"!%M"),
                LvalueRef::bind(a.as_pointer()),
                Ptr::<Vec<i8>>::null(),
                Ptr::<std_chrono_duration_long__std_ratio_60__1__>::null(),
            )
        };
        {
            temporary!(__tmp_630: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            assert!(
                ((*in_.borrow()).is_failed())
                    && ({
                        temporary!(
                            __tmp_630 =
                                Rc::new(RefCell::new({ operator_literal_min_123(620_u64,) }))
                        );
                        operator_eq_102(
                            LvalueRef::bind(a.as_pointer()),
                            LvalueRef::bind(__tmp_630.as_pointer()),
                        )
                    })
            )
        };
    }
    return 0;
}
pub fn basic_string_construct_167(
    __return: Ptr<Vec<i8>>,
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            {
                let mut __tmp_631 = { first.read() };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_631);
                    (*__b0).push(0)
                })
            };
        }
        first.prefix_inc();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_construct_292(
    __return: Ptr<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __tmp_632 = {
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .const_cast()
                        .read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_632);
                    (*__b0).push(0)
                })
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_construct_396(
    __return: Ptr<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __tmp_633 = {
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_633);
                    (*__b0).push(0)
                })
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_append_249(
    self_: LvalueRef<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) -> LvalueRef<Vec<i8>> {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        temporary!(__tmp_635: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_636: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_637: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_634 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_635,
                            Constructor::construct(
                                __tmp_635.as_pointer(),
                                (((first).clone()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_636,
                            Constructor::construct(
                                __tmp_636.as_pointer(),
                                (((last).clone()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(__tmp_637 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_396(
                            __v.as_pointer(),
                            ParameterObject::bind(__tmp_635.as_pointer()),
                            ParameterObject::bind(__tmp_636.as_pointer()),
                            LvalueRef::bind(__tmp_637.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_634).chars()));
            (self_).clone()
        }
    });
}
pub fn basic_string_insert_184(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut n: usize,
    mut c: i8,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        let mut __tmp_638 = {
            vec![c; (n) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>()
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars(pos, (__tmp_638).chars()));
        (self_).clone()
    });
}
pub fn basic_string_insert_185(
    __return: Ptr<RandomAccessIterator<i8>>,
    self_: LvalueRef<Vec<i8>>,
    position: ParameterObject<RandomAccessIterator<i8>>,
    mut c: i8,
) {
    let position = position.as_pointer();
    let self_ = self_.as_pointer();
    let mut pos: usize = {
        temporary!(__tmp_640: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(
            __tmp_640 = Rc::new(RefCell::new(RandomAccessIterator::Vec(self_.decay())))
        ),)
        {
            (__tmp_639,) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((position).clone()).bind_lvalue_const(),
                    ((__tmp_639).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }) as usize
    };
    {
        let mut __tmp_641 = {
            vec![c; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>()
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars(pos, (__tmp_641).chars()));
    };
    {
        temporary!(__tmp_642: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(pos as isize));
            Addition::addition(
                __return.clone(),
                (temporary!(
                    __tmp_642 = Rc::new(RefCell::new(RandomAccessIterator::Vec(self_.decay())))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    };
    return;
}
pub fn basic_string_convert_168(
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
pub fn basic_string_operator_PlusEqual_247(
    self_: LvalueRef<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let view = view.const_cast();
    return LvalueRef::bind({
        let mut __tmp_643 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_644 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let __s = (__tmp_643).with_slice(__tmp_644, |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        (self_).clone()
    });
}
pub fn basic_string_append_183(
    self_: LvalueRef<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let view = view.const_cast();
    return LvalueRef::bind({
        let mut __tmp_645 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_646 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let __s = (__tmp_645).with_slice(__tmp_646, |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        (self_).clone()
    });
}
pub fn char_traits_eq_161(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_160(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { ((a.read()) as u8) as i32 } < { ((b.read()) as u8) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_eof_304() -> i32 {
    return -1_i32 as i32;
}
pub fn char_traits_to_char_type_306(c: LvalueRef<Const<i32>>) -> i8 {
    let c = c.const_cast();
    return (c.read()) as i8;
}
pub fn char_traits_eq_int_type_305(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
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
    let _ = num_31.with(|_| ());
    let _ = den_32.with(|_| ());
    let _ = num_34.with(|_| ());
    let _ = den_35.with(|_| ());
    let _ = num_36.with(|_| ());
    let _ = den_37.with(|_| ());
    let _ = num_38.with(|_| ());
    let _ = den_39.with(|_| ());
    let _ = num_41.with(|_| ());
    let _ = den_42.with(|_| ());
    let _ = num_43.with(|_| ());
    let _ = den_44.with(|_| ());
    let _ = __is_ratio_v_46.with(|_| ());
    let _ = __is_ratio_v_47.with(|_| ());
    let _ = __is_ratio_v_48.with(|_| ());
    let _ = __is_ratio_v_49.with(|_| ());
    let _ = __is_ratio_v_50.with(|_| ());
    let _ = __is_ratio_v_51.with(|_| ());
    let _ = __is_ratio_v_52.with(|_| ());
    let _ = __is_ratio_v_53.with(|_| ());
    let _ = __is_ratio_v_54.with(|_| ());
    let _ = __is_ratio_v_55.with(|_| ());
    let _ = __is_ratio_v_56.with(|_| ());
    let _ = __is_ratio_v_57.with(|_| ());
    let _ = __is_ratio_v_58.with(|_| ());
    let _ = __is_ratio_v_59.with(|_| ());
    let _ = __is_ratio_v_60.with(|_| ());
    let _ = ratio_less_v_61.with(|_| ());
    let _ = ratio_less_v_63.with(|_| ());
    let _ = ratio_less_v_64.with(|_| ());
    let _ = treat_as_floating_point_v_75.with(|_| ());
    let _ = is_steady_122.with(|_| ());
    let _ = in_place_index_125.with(|_| ());
    let _ = npos_159.with(|_| ());
    let _ = fractional_width_225.with(|_| ());
    let _ = fractional_width_226.with(|_| ());
    let _ = fractional_width_227.with(|_| ());
    let _ = fractional_width_228.with(|_| ());
    let _ = January_229.with(|_| ());
    let _ = Sunday_230.with(|_| ());
    let _ = Monday_231.with(|_| ());
    let _ = Thursday_232.with(|_| ());
    let _ = __chrono_month_233.with(|_| ());
    let _ = __chrono_day_234.with(|_| ());
    let _ = __chrono_weekday_235.with(|_| ());
    let _ = __chrono_duration_236.with(|_| ());
    let _ = __chrono_date_237.with(|_| ());
    let _ = __chrono_date_time_238.with(|_| ());
    let _ = __chrono_all_239.with(|_| ());
    let _ = __has_operator_271.with(|_| ());
    let _ = __has_operator_273.with(|_| ());
    let _ = __has_operator_274.with(|_| ());
    let _ = __has_operator_276.with(|_| ());
    let _ = __has_operator_277.with(|_| ());
    let _ = __has_operator_279.with(|_| ());
    let _ = __has_operator_280.with(|_| ());
    let _ = __has_operator_281.with(|_| ());
    let _ = __has_operator_282.with(|_| ());
    let _ = __has_operator_283.with(|_| ());
    let _ = __has_operator_284.with(|_| ());
    let _ = __has_operator_285.with(|_| ());
    let _ = __has_operator_286.with(|_| ());
    let _ = __has_operator_287.with(|_| ());
    let _ = none_303.with(|_| ());
    let _ = value_327.with(|_| ());
    let _ = value_328.with(|_| ());
    let _ = value_329.with(|_| ());
    let _ = value_330.with(|_| ());
    let _ = value_331.with(|_| ());
    let _ = value_332.with(|_| ());
    let _ = value_333.with(|_| ());
    let _ = value_334.with(|_| ());
    let _ = value_335.with(|_| ());
    let _ = value_336.with(|_| ());
    let _ = value_337.with(|_| ());
}
