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
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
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
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_3: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( { duration_cast_2 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_4: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(( { duration_cast_3 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000__ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_5: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(( { duration_cast_4 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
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
        return {
            temporary!(__tmp_6: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_6 =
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
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_7: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(( { duration_cast_5 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_8: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(( { duration_cast_6 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_9: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(( { duration_cast_7 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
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
                            Rc::new(RefCell::new(({ std_chrono_duration_values_long_::zero() })))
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
                            Rc::new(RefCell::new(({ std_chrono_duration_values_long_::min() })))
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
                            Rc::new(RefCell::new(({ std_chrono_duration_values_long_::max() })))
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
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_13: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(( { duration_cast_8 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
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
        return this.with(|__s| __s.count_);
    }
    pub fn operator_rem_assign_18_long(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_60__1__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = other.with(|__s| __s.count_);
            field!(this, count_).with_mut(|__v| *__v = *__v % __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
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
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn constructor_3_3(this: Ptr<Self>, count: LvalueRef<Const<u32>>) {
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
pub struct std_chrono_duration_long__std_ratio_86400__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_86400__1__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = other.with(|__s| __s.count_);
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
                            Rc::new(RefCell::new(({ std_chrono_duration_values_long_::zero() })))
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
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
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
pub struct std_chrono_duration_long__std_ratio_31556952__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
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
pub struct std_chrono_duration_long__std_ratio_2629746__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
}
impl std_chrono_duration_long_double__std_ratio_1__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<f64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as f64));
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
        return this.with(|__s| __s.count_);
    }
}
impl std_chrono_duration_double__std_ratio_1__1000__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<f64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as f64));
    }
}
impl std_chrono_duration_double__std_ratio_1__1000__ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long_double__std_ratio_1__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_15: Value<std_chrono_duration_double__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_double__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(( { duration_cast_9 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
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
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, since_epoch_).write(({ std_chrono_duration_long__std_ratio_1__1__::zero() }));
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
        return this.with(|__s| __s.since_epoch_);
    }
    pub fn min()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_16: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(( { std_chrono_duration_long__std_ratio_1__1__::min ( ) } ) ))) )) ;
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
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(( { std_chrono_duration_long__std_ratio_1__1__::max ( ) } ) ))) )) ;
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
            .write(({ std_chrono_duration_long__std_ratio_86400__1__::zero() }));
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
        return this.with(|__s| __s.since_epoch_);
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
        return this.with(|__s| __s.since_epoch_);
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
        return (-9223372036854775808 as i64);
    }
}
pub fn duration_cast_10(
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
                    __tmp_18 = Rc::new(RefCell::new(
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
        temporary!(__tmp_19: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_19 = Rc::new(RefCell::new(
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
pub fn duration_cast_8(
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
                    __tmp_20 = Rc::new(RefCell::new(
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
pub fn duration_cast_5(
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
                    __tmp_21 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_60__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((60 as i64) as i64) })
                        } else {
                            if ((60 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_60__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_60__1__::count(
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
pub fn duration_cast_6(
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
                    __tmp_22 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_86400__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((86400 as i64) as i64) })
                        } else {
                            if ((86400 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_86400__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_86400__1__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((86400 as i64) as i64) })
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
pub fn duration_cast_11(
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
                    __tmp_23 = Rc::new(RefCell::new(
                        (if ((86400 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_1__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((1 as i64) as i64) })
                        } else {
                            if ((1 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_1__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((86400 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((1 as i64) as i64) })
                                } / { ((86400 as i64) as i64) })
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
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_24: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_24 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((3600 as i64) as i64) })
                        } else {
                            if ((3600 as i64) == 1_i64) {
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
                                    } * { ((3600 as i64) as i64) })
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
pub fn duration_cast_2(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_25: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_25 = Rc::new(RefCell::new(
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
pub fn duration_cast_12(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_3600__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_26: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_3600__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_26 = Rc::new(RefCell::new(
                        (if ((3600000 as i64) == 1_i64) {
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
                                } / { ((3600000 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1000__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((1 as i64) as i64) })
                                } / { ((3600000 as i64) as i64) })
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
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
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
                    __tmp_27 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((3600000 as i64) as i64) })
                        } else {
                            if ((3600000 as i64) == 1_i64) {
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
                                    } * { ((3600000 as i64) as i64) })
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
pub fn duration_cast_13(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_28: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_28 = Rc::new(RefCell::new(
                        (if ((60000 as i64) == 1_i64) {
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
                                } / { ((60000 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1000__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((1 as i64) as i64) })
                                } / { ((60000 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_4(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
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
                    __tmp_29 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_60__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((60000 as i64) as i64) })
                        } else {
                            if ((60000 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_60__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_60__1__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((60000 as i64) as i64) })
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
pub fn duration_cast_14(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_30: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_30 = Rc::new(RefCell::new(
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
pub fn duration_cast_15(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_31: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_31 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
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
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1000__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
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
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_32: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_32 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((3600000000000 as i64) as i64) })
                        } else {
                            if ((3600000000000 as i64) == 1_i64) {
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
                                    } * { ((3600000000000 as i64) as i64) })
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
pub fn duration_cast_9(
    d: LvalueRef<Const<std_chrono_duration_long_double__std_ratio_1__1__>>,
) -> std_chrono_duration_double__std_ratio_1__1000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_33: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_double__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_double__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_33 = Rc::new(RefCell::new(if ((1 as i64) == 1_i64) {
                        ({
                            (({
                                std_chrono_duration_long_double__std_ratio_1__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as f64)
                        } * { ((1000 as i64) as f64) })
                    } else {
                        if ((1000 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long_double__std_ratio_1__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as f64)
                            } / { ((1 as i64) as f64) })
                        } else {
                            ({
                                ({
                                    (({
                                        std_chrono_duration_long_double__std_ratio_1__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as f64)
                                } * { ((1000 as i64) as f64) })
                            } / { ((1 as i64) as f64) })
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
pub fn operator_add_16(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_35: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_34 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_35 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } + {
                            ({
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_36 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_add_17(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_38: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_37 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_38, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(__tmp_38.as_pointer(), LvalueRef::bind((a ).clone() )) )) , )
                            })
                        } + {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_39 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_add_18(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_41: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_40 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_41 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } + {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_42, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_3(__tmp_42.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            })
                        })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_19(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_44: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_43 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_44 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } + {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_45 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_sub_20(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_47: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_46 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_47 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } - {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_48, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_3(__tmp_48.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            })
                        })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_21(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_50: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_49 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_50 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } - {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_51, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_4(__tmp_51.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            })
                        })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_22(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_53: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_54: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_52 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_53 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } - {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_54, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(__tmp_54.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            })
                        })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_23(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_56: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_55 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count ( LvalueRef::bind(temporary!(__tmp_56, std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(__tmp_56.as_pointer(), LvalueRef::bind((a ).clone() )) )) , )
                            })
                        } - {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_57 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_eq_24(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_58: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            ({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_58 = Rc::new(RefCell::new(a.read()))
                )))
            })
        } == {
            ({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_59 = Rc::new(RefCell::new(b.read()))
                )))
            })
        })
    };
}
pub fn operator_cmp_25(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_60: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_60 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_61 = Rc::new(RefCell::new(b.read()))),
                ))
            }),
        ))
    };
}
pub fn operator_cmp_26(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_62: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_62,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                        __tmp_62.as_pointer(),
                        LvalueRef::bind((a).clone())
                    )
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_63 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_27(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_64: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_64 = Rc::new(RefCell::new(a.read()))
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_65 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_28(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_66: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_66,
                    std_chrono_duration_long__std_ratio_1__1000__::constructor_4_2(
                        __tmp_66.as_pointer(),
                        LvalueRef::bind((a).clone())
                    )
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_67 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn floor_29(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_86400__1__> = Rc::new(RefCell::new(
        ({ duration_cast_11(LvalueRef::bind((d).clone())) }),
    ));
    if libcc2rs::is_gt(
        ({
            operator_cmp_26(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind((d).clone()),
            )
        }),
    ) {
        return {
            temporary!(__tmp_68: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_68 = Rc::new(RefCell::new(
                            (({
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(t.as_pointer()),
                                )
                            }) - 1_i64)
                        ))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    return (*t.borrow());
}
pub fn floor_30(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_1__1__> = Rc::new(RefCell::new(
        ({ duration_cast_14(LvalueRef::bind((d).clone())) }),
    ));
    if libcc2rs::is_gt(
        ({
            operator_cmp_28(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind((d).clone()),
            )
        }),
    ) {
        return {
            temporary!(__tmp_69: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_69 = Rc::new(RefCell::new(
                            (({
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    t.as_pointer(),
                                ))
                            }) - 1_i64)
                        ))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    return (*t.borrow());
}
pub fn round_31(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    let below: Value<std_chrono_duration_long__std_ratio_1__1__> =
        Rc::new(RefCell::new(({ floor_30(LvalueRef::bind((d).clone())) })));
    object!(
        above,
        (std_chrono_duration_long__std_ratio_1__1__),
        |above| {
            temporary!(__tmp_70: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                above.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_70 = Rc::new(RefCell::new(
                        (({
                            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                below.as_pointer(),
                            ))
                        }) + 1_i64)
                    ))
                )),
            )
        }
    );
    let to_below: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new(
        ({
            operator_sub_22(
                LvalueRef::bind((d).clone()),
                LvalueRef::bind(below.as_pointer()),
            )
        }),
    ));
    let to_above: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new(
        ({
            operator_sub_23(
                LvalueRef::bind(above.as_pointer()),
                LvalueRef::bind((d).clone()),
            )
        }),
    ));
    if ({
        operator_eq_24(
            LvalueRef::bind(to_below.as_pointer()),
            LvalueRef::bind(to_above.as_pointer()),
        )
    }) {
        return if ((({
            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(below.as_pointer()))
        }) % 2_i64)
            == 0_i64)
        {
            (*below.borrow())
        } else {
            (*above.borrow())
        };
    }
    return if libcc2rs::is_lt(
        ({
            operator_cmp_27(
                LvalueRef::bind(to_below.as_pointer()),
                LvalueRef::bind(to_above.as_pointer()),
            )
        }),
    ) {
        (*below.borrow())
    } else {
        (*above.borrow())
    };
}
pub fn abs_32(
    d: std_chrono_duration_long__std_ratio_1__1000__,
) -> std_chrono_duration_long__std_ratio_1__1000__ {
    let d: Value<std_chrono_duration_long__std_ratio_1__1000__> = Rc::new(RefCell::new(d));
    return {
        temporary!(__tmp_72: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_71: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            libcc2rs::is_gteq(
                ({
                    temporary!(
                        __tmp_71 = Rc::new(RefCell::new(
                            ({ std_chrono_duration_long__std_ratio_1__1000__::zero() })
                        ))
                    );
                    operator_cmp_27(
                        LvalueRef::bind(d.as_pointer()),
                        LvalueRef::bind(__tmp_71.as_pointer()),
                    )
                }),
            )
        } {
            (*d.borrow())
        } else {
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_72 = Rc::new(RefCell::new(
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
pub fn floor_33(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t = t.const_cast();
    return {
        temporary!(__tmp_74: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_73 = Rc::new(RefCell::new(( { temporary!(__tmp_74 = Rc::new(RefCell::new(( { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) } ) ))); floor_29 ( LvalueRef ::bind ( __tmp_74.as_pointer() ) , ) } ) ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_34(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_76: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_75: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_75 = Rc::new(RefCell::new(( { temporary!(__tmp_76 = Rc::new(RefCell::new(( { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) } ) ))); operator_add_16 ( LvalueRef ::bind ( __tmp_76.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) } ) ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}pub fn operator_add_35 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__ >>, ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_78: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_77 = Rc::new(RefCell::new(( { temporary!(__tmp_78 = Rc::new(RefCell::new(( { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) } ) ))); operator_add_18 ( LvalueRef ::bind ( __tmp_78.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) } ) ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}pub fn operator_add_36 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_80: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_79: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_79 = Rc::new(RefCell::new(( { temporary!(__tmp_80 = Rc::new(RefCell::new(( { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) } ) ))); operator_add_19 ( LvalueRef ::bind ( __tmp_80.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) } ) ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_cmp_37(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_81: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_82: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_81 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            temporary!(
                __tmp_82 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_cmp_25(
                LvalueRef::bind(__tmp_81.as_pointer()),
                LvalueRef::bind(__tmp_82.as_pointer()),
            )
        })
    };
}
pub fn __read_clock_38(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let time: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_83 = { (time.as_pointer()) };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw((id))) {
            Ok(__ts) => {
                (__tmp_83).with_mut(|__t| {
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
        temporary!(__tmp_84: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_84 = Rc::new(RefCell::new(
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
    pub static is_steady_39: Value<bool> = Rc::new(RefCell::new(false));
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
            temporary!(__tmp_85: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_85 = Rc::new(RefCell::new(( { __read_clock_38 ( libc::CLOCK_REALTIME , ) } ) ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t = t.const_cast();
        return {
            temporary!(__tmp_87: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_86: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_86 = Rc::new(RefCell::new(
                        ({
                            temporary!(
                                __tmp_87 = Rc::new(RefCell::new(
                                    ({
                                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , )
                                    })
                                ))
                            );
                            duration_cast_10(LvalueRef::bind(__tmp_87.as_pointer()))
                        })
                    ))
                )))
            }) as ::libc::time_t)
        };
    }    pub fn from_time_t ( t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let t: Value<::libc::time_t> = Rc::new(RefCell::new(t));
        return {
            temporary!(__tmp_89: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_88: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_88, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_88.as_pointer(), LvalueRef::bind(temporary!(__tmp_89, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_89.as_pointer(), LvalueRef::bind((t .as_pointer() ).reinterpret_cast::<i64 >() )) ) )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
pub fn operator_literal_h_40(mut n: u64) -> std_chrono_duration_long__std_ratio_3600__1__ {
    return {
        temporary!(__tmp_90: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_3600__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_90 = Rc::new(RefCell::new((n as i64))))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_literal_min_41(mut n: u64) -> std_chrono_duration_long__std_ratio_60__1__ {
    return {
        temporary!(__tmp_91: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_91 = Rc::new(RefCell::new((n as i64))))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_literal_s_42(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1__ {
    return {
        temporary!(__tmp_92: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_92 = Rc::new(RefCell::new((n as i64))))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_literal_s_43(n: f64) -> std_chrono_duration_long_double__std_ratio_1__1__ {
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
pub fn operator_literal_ms_44(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1000__ {
    return {
        temporary!(__tmp_93: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_93 = Rc::new(RefCell::new((n as i64))))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_literal_ns_45(mut n: u64) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    return {
        temporary!(__tmp_94: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_94 = Rc::new(RefCell::new((n as i64))))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_46 {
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
    pub fn __value32(this: Ptr<Self>) -> Ptr<anon_46> {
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_local_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_last_spec {}
libcc2rs::shared_static!(
    pub static last_47: Value<std_chrono_last_spec> =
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
        field!(this, value_).write((value as u8));
    }
    pub fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) as u32);
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((this.with(|__s| __s.value_) as i32) >= 1)
            && ((this.with(|__s| __s.value_) as i32) <= 31);
    }
    pub fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_96: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_95: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_95,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_95.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_96 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_95.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_98: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_97: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_97,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_97.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_98 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_97.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_pointer();
        let mut old: std_chrono_day = (*this.upgrade().deref());
        {
            temporary!(__tmp_100: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_99: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_99,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_99.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_100 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_99.as_pointer()),
                )
            })
        };
        return old;
    }
    pub fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_pointer();
        let mut old: std_chrono_day = (*this.upgrade().deref());
        {
            temporary!(__tmp_102: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_101: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_101,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_101.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_102 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_101.as_pointer()),
                )
            })
        };
        return old;
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = ({
            std_chrono_day::__add(
                (this.with(|__s| __s.value_) as u32),
                ({
                    std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                        (n).clone(),
                    ))
                }),
            )
        });
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = ({
            std_chrono_day::__add(
                (this.with(|__s| __s.value_) as u32),
                -({
                    std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                        (n).clone(),
                    ))
                }),
            )
        });
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_day>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ (this.with(|__s| __s.value_) as i32) } == {
            (other.with(|__s| __s.value_) as i32)
        });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_day>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.value_) as i32),
            &(other.with(|__s| __s.value_) as i32),
        ));
    }
    fn __add(mut value: u32, mut n: i64) -> u8 {
        return (((value as i64) + n) as u8);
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
        field!(this, value_).write((value as u8));
    }
    pub fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) as u32);
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((this.with(|__s| __s.value_) as i32) >= 1)
            && ((this.with(|__s| __s.value_) as i32) <= 12);
    }
    pub fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_104: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_103: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_103,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_103.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_104 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_103.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_106: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_105: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_105,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_105.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_106 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_105.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_pointer();
        let mut old: std_chrono_month = (*this.upgrade().deref());
        {
            temporary!(__tmp_108: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_107: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_107,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_107.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_108 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_107.as_pointer()),
                )
            })
        };
        return old;
    }
    pub fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_pointer();
        let mut old: std_chrono_month = (*this.upgrade().deref());
        {
            temporary!(__tmp_110: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_109: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_109,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_109.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_110 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_109.as_pointer()),
                )
            })
        };
        return old;
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_month> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = ({
            std_chrono_month::__add(
                (this.with(|__s| __s.value_) as u32),
                ({
                    std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                        (n).clone(),
                    ))
                }),
            )
        });
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_month> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = ({
            std_chrono_month::__add(
                (this.with(|__s| __s.value_) as u32),
                -({
                    std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                        (n).clone(),
                    ))
                }),
            )
        });
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ (this.with(|__s| __s.value_) as i32) } == {
            (other.with(|__s| __s.value_) as i32)
        });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.value_) as i32),
            &(other.with(|__s| __s.value_) as i32),
        ));
    }
    fn __add(mut value: u32, mut n: i64) -> u8 {
        let mut month: i64 = ((((value as i64) + n) - 1_i64) % 12_i64);
        return (((if (month < 0_i64) {
            (month + 12_i64)
        } else {
            month
        }) + 1_i64) as u8);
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
        field!(this, value_).write((value as i16));
    }
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) as i32);
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((this.with(|__s| __s.value_) as i32) != -32768_i32);
    }
    pub fn operator_pos(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.const_cast();
        return (*this.upgrade().deref());
    }
    pub fn operator_neg(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.const_cast();
        return {
            let __v: Value<std_chrono_year> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year::constructor_2(__v.as_pointer(), -(this.with(|__s| __s.value_) as i32));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn is_leap(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (((this.with(|__s| __s.value_) as i32) % 4) == 0)
            && ((((this.with(|__s| __s.value_) as i32) % 100) != 0)
                || (((this.with(|__s| __s.value_) as i32) % 400) == 0));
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
            temporary!(__tmp_112: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_111: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_111,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_111.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_112 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_111.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_11(this: LvalueRef<Self>) -> LvalueRef<std_chrono_year> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_114: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_113: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_113,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_113.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_114 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_113.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_pointer();
        let mut old: std_chrono_year = (*this.upgrade().deref());
        {
            temporary!(__tmp_116: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_115: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_115,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_115.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_116 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_115.as_pointer()),
                )
            })
        };
        return old;
    }
    pub fn operator_post_dec_13(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_pointer();
        let mut old: std_chrono_year = (*this.upgrade().deref());
        {
            temporary!(__tmp_118: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_117: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_117,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_117.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_118 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_117.as_pointer()),
                )
            })
        };
        return old;
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = (({ (this.with(|__s| __s.value_) as i64) } + {
            ({
                std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                    (n).clone(),
                ))
            })
        }) as i16);
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = (({ (this.with(|__s| __s.value_) as i64) } - {
            ({
                std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                    (n).clone(),
                ))
            })
        }) as i16);
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ (this.with(|__s| __s.value_) as i32) } == {
            (other.with(|__s| __s.value_) as i32)
        });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.value_) as i32),
            &(other.with(|__s| __s.value_) as i32),
        ));
    }
}
pub fn operator_add_48(
    a: LvalueRef<Const<std_chrono_year>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        let __v: Value<std_chrono_year> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_year::constructor_2(
            __v.as_pointer(),
            (({ (({ std_chrono_year::to_i32(LvalueRef::bind((a).clone())) }) as i64) } + {
                ({
                    std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                        (n).clone(),
                    ))
                })
            }) as i32),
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
        field!(this, value_).write((if (value == 7_u32) { 0_u32 } else { value } as u8));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        field!(this, value_).write({ temporary!(__tmp_119: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_weekday::__of ( ( { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_119 = Rc::new(RefCell::new(( { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) } ) )))) , ) } ) , ) } ) } );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        field!(this, value_).write({ temporary!(__tmp_120: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_weekday::__of ( ( { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_120 = Rc::new(RefCell::new(( { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) } ) )))) , ) } ) , ) } ) } );
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((this.with(|__s| __s.value_) as i32) <= 6);
    }
    pub fn c_encoding(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) as u32);
    }
    pub fn iso_encoding(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return (if ((this.with(|__s| __s.value_) as i32) == 0) {
            7
        } else {
            (this.with(|__s| __s.value_) as i32)
        } as u32);
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_weekday>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ (this.with(|__s| __s.value_) as i32) } == {
            (other.with(|__s| __s.value_) as i32)
        });
    }
    pub fn operator_inc_9(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_122: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_121: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_121,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_121.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_122 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_121.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_10(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_124: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_123: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_123,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_123.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_124 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_123.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_11(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_pointer();
        let mut old: std_chrono_weekday = (*this.upgrade().deref());
        {
            temporary!(__tmp_126: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_125: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_125,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_125.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_126 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_125.as_pointer()),
                )
            })
        };
        return old;
    }
    pub fn operator_post_dec_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_pointer();
        let mut old: std_chrono_weekday = (*this.upgrade().deref());
        {
            temporary!(__tmp_128: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_127: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_127,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_127.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_128 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_127.as_pointer()),
                )
            })
        };
        return old;
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = ({
            std_chrono_weekday::__of(
                ({ ((this.with(|__s| __s.value_) as i64) - 4_i64) } + {
                    ({
                        std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                            (n).clone(),
                        ))
                    })
                }),
            )
        });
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
            temporary!(__tmp_130: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_129: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_129,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                        __tmp_129.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_130 = Rc::new(RefCell::new(
                                -({
                                    std_chrono_duration_long__std_ratio_86400__1__::count(
                                        LvalueRef::bind((n).clone()),
                                    )
                                })
                            ))
                        ))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_129.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    fn __of(mut n: i64) -> u8 {
        let mut day: i64 = ((n + 4_i64) % 7_i64);
        return (if (day < 0_i64) { (day + 7_i64) } else { day } as u8);
    }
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
        field!(this, index_).write((index as u8));
    }
    pub fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.const_cast();
        return this.with(|__s| __s.weekday_);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.index_) as u32);
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_chrono_weekday::ok(LvalueRef::bind(field_ptr!(this, weekday_))) })
            && ((this.with(|__s| __s.index_) as i32) >= 1)
            && ((this.with(|__s| __s.index_) as i32) <= 5);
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
        }) && ({ (this.with(|__s| __s.index_) as i32) } == {
            (_a0.with(|__s| __s.index_) as i32)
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
        return this.with(|__s| __s.weekday_);
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_chrono_weekday::ok(LvalueRef::bind(field_ptr!(this, weekday_))) });
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_weekday_last>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({
            std_chrono_weekday::operator_eq(
                LvalueRef::bind(field_ptr!(this, weekday_)),
                LvalueRef::bind(field_ptr!(_a0, weekday_)),
            )
        });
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
        return this.with(|__s| __s.month_);
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_chrono_month::ok(LvalueRef::bind(field_ptr!(this, month_))) });
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_month_day_last>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({
            std_chrono_month::operator_eq(
                LvalueRef::bind(field_ptr!(this, month_)),
                LvalueRef::bind(field_ptr!(_a0, month_)),
            )
        });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month_day_last>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_chrono_month::operator_cmp(
                LvalueRef::bind(field_ptr!(this, month_)),
                LvalueRef::bind(field_ptr!(other, month_)),
            )
        });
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
        return this.with(|__s| __s.year_);
    }
    pub fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.const_cast();
        return this.with(|__s| __s.month_);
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
            ({
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, year_)),
                    LvalueRef::bind(field_ptr!(other, year_)),
                )
            })
        } else {
            ({
                std_chrono_month::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, month_)),
                    LvalueRef::bind(field_ptr!(other, month_)),
                )
            })
        };
    }
}
pub fn operator_add_49(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    let mut m: i64 = {
        temporary!(__tmp_131: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            ((({
                std_chrono_month::to_u32(LvalueRef::bind(temporary!(
                    __tmp_131 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month::month(LvalueRef::bind((a).clone()),) })
                    ))
                )))
            }) as i64)
                - 1_i64)
        } + {
            ({
                std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                    (n).clone(),
                ))
            })
        })
    };
    let mut y: i64 = if (m >= 0_i64) {
        (m / 12_i64)
    } else {
        -((11_i64 - m) / 12_i64)
    };
    return {
        temporary!(__tmp_133: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_132: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_134: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_132,
                    std_chrono_year::constructor_2(
                        __tmp_132.as_pointer(),
                        (({
                            (({
                                std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                                    __tmp_133 = Rc::new(RefCell::new(
                                        ({
                                            std_chrono_year_month::year(LvalueRef::bind(
                                                (a).clone(),
                                            ))
                                        })
                                    ))
                                )))
                            }) as i64)
                        } + { y }) as i32)
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_134,
                    std_chrono_month::constructor_2(
                        __tmp_134.as_pointer(),
                        (((m - (y * 12_i64)) + 1_i64) as u32)
                    )
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_50(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_136: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_135: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_137: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_135 = Rc::new(RefCell::new(
                        ({
                            temporary!(
                                __tmp_136 = Rc::new(RefCell::new(
                                    ({
                                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                                    })
                                ))
                            );
                            operator_add_48(
                                LvalueRef::bind(__tmp_136.as_pointer()),
                                LvalueRef::bind((n).clone()),
                            )
                        })
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_137 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month::month(LvalueRef::bind((a).clone()),) })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_51(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_139: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_138: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_138,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_138.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_139 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_49(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_138.as_pointer()),
            )
        })
    };
}
pub fn operator_sub_52(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_141: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_140: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_140,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_140.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_141 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_50(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_140.as_pointer()),
            )
        })
    };
}
impl std_chrono_year_month {
    pub fn operator_add_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = ({
            operator_add_49(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        });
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
        let __rhs = ({
            operator_sub_51(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        });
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
        let __rhs = ({
            operator_add_50(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        });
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
        let __rhs = ({
            operator_sub_52(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        });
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
        this.write ( { temporary!(__tmp_142: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_year_month_day::__of ( ( { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_142 = Rc::new(RefCell::new(( { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) } ) )))) , ) } ) , ) } ) } ) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        this.write ( { temporary!(__tmp_143: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_year_month_day::__of ( ( { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_143 = Rc::new(RefCell::new(( { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) } ) )))) , ) } ) , ) } ) } ) ;
    }
    pub fn constructor_5(this: Ptr<Self>, date: LvalueRef<Const<std_chrono_year_month_day_last>>) {
        let date = date.const_cast();
        field!(this, year_)
            .write(({ std_chrono_year_month_day_last::year(LvalueRef::bind((date).clone())) }));
        field!(this, month_)
            .write(({ std_chrono_year_month_day_last::month(LvalueRef::bind((date).clone())) }));
        field!(this, day_)
            .write(({ std_chrono_year_month_day_last::day(LvalueRef::bind((date).clone())) }));
    }
    pub fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.const_cast();
        return this.with(|__s| __s.year_);
    }
    pub fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.const_cast();
        return this.with(|__s| __s.month_);
    }
    pub fn day(this: LvalueRef<Const<Self>>) -> std_chrono_day {
        let this = this.const_cast();
        return this.with(|__s| __s.day_);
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
            (({ std_chrono_month::to_u32(LvalueRef::bind(field_ptr!(this, month_))) }) as i64);
        let mut y: i64 = ((({ std_chrono_year::to_i32(LvalueRef::bind(field_ptr!(this, year_))) })
            as i64)
            - ((if (m <= 2_i64) { 1 } else { 0 }) as i64));
        let mut era: i64 = ((if (y >= 0_i64) { y } else { (y - 399_i64) }) / 400_i64);
        let mut of_era: i64 = (y - (era * 400_i64));
        let mut of_year: i64 = (((((153_i64
            * (if (m > 2_i64) {
                (m - 3_i64)
            } else {
                (m + 9_i64)
            }))
            + 2_i64)
            / 5_i64)
            + (({ std_chrono_day::to_u32(LvalueRef::bind(field_ptr!(this, day_))) }) as i64))
            - 1_i64);
        let mut n: i64 = ((((of_era * 365_i64) + (of_era / 4_i64)) - (of_era / 100_i64)) + of_year);
        return {
            temporary!(__tmp_145: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_144: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_144, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(__tmp_144.as_pointer(), LvalueRef::bind(temporary!(__tmp_145 = Rc::new(RefCell::new(( ( ( era * 146097_i64 ) + n ) - 719468_i64 ) ))) )) ) )) ;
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
            temporary!(__tmp_147: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_146: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_146 = Rc::new(RefCell::new(( { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_147 = Rc::new(RefCell::new(( { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind((this ).clone()) , ) } ) )))) , ) } ) ))) )) ;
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
            return ({
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, year_)),
                    LvalueRef::bind(field_ptr!(other, year_)),
                )
            });
        }
        if !({
            std_chrono_month::operator_eq(
                LvalueRef::bind(field_ptr!(this, month_)),
                LvalueRef::bind(field_ptr!(other, month_)),
            )
        }) {
            return ({
                std_chrono_month::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, month_)),
                    LvalueRef::bind(field_ptr!(other, month_)),
                )
            });
        }
        return ({
            std_chrono_day::operator_cmp(
                LvalueRef::bind(field_ptr!(this, day_)),
                LvalueRef::bind(field_ptr!(other, day_)),
            )
        });
    }
    pub fn __last(
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
    ) -> u32 {
        let y = y.const_cast();
        let m = m.const_cast();
        let mut n: u32 = ({ std_chrono_month::to_u32(LvalueRef::bind((m).clone())) });
        if (n == 2_u32) {
            return (if ({ std_chrono_year::is_leap(LvalueRef::bind((y).clone())) }) {
                29
            } else {
                28
            } as u32);
        }
        return (if (n == 4_u32) || (n == 6_u32) || (n == 9_u32) || (n == 11_u32) {
            30
        } else {
            31
        } as u32);
    }
    fn __of(mut n: i64) -> std_chrono_year_month_day {
        n += 719468_i64;
        let mut era: i64 = ((if (n >= 0_i64) { n } else { (n - 146096_i64) }) / 146097_i64);
        let mut of_era: i64 = (n - (era * 146097_i64));
        let mut y: i64 = ((((of_era - (of_era / 1460_i64)) + (of_era / 36524_i64))
            - (of_era / 146096_i64))
            / 365_i64);
        let mut of_year: i64 = (of_era - (((365_i64 * y) + (y / 4_i64)) - (y / 100_i64)));
        let mut m: i64 = (((5_i64 * of_year) + 2_i64) / 153_i64);
        let mut d: i64 = ((of_year - (((153_i64 * m) + 2_i64) / 5_i64)) + 1_i64);
        return {
            temporary!(__tmp_148: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_149: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_150: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_year_month_day> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_year_month_day::constructor_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_148,
                        std_chrono_year::constructor_2(
                            __tmp_148.as_pointer(),
                            (((y + (era * 400_i64)) + ((if (m >= 10_i64) { 1 } else { 0 }) as i64))
                                as i32)
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_149,
                        std_chrono_month::constructor_2(
                            __tmp_149.as_pointer(),
                            (if (m < 10_i64) {
                                (m + 3_i64)
                            } else {
                                (m - 9_i64)
                            } as u32)
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_150,
                        std_chrono_day::constructor_2(__tmp_150.as_pointer(), (d as u32))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
pub fn operator_add_53(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_152: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_153: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_151: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_151,
                std_chrono_year_month::constructor_2(
                    __tmp_151.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_152 = Rc::new(RefCell::new(
                            ({ std_chrono_year_month_day::year(LvalueRef::bind((a).clone()),) })
                        ))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_153 = Rc::new(RefCell::new(
                            ({ std_chrono_year_month_day::month(LvalueRef::bind((a).clone()),) })
                        ))
                    ))
                )
            );
            operator_add_49(
                LvalueRef::bind(__tmp_151.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        })
    }));
    return {
        temporary!(__tmp_154: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_155: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_156: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_154 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()),) })
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_155 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month::month(LvalueRef::bind(m.as_pointer()),) })
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_156 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month_day::day(LvalueRef::bind((a).clone()),) })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_54(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_158: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_157: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_159: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_160: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_157 = Rc::new(RefCell::new(
                        ({
                            temporary!(
                                __tmp_158 = Rc::new(RefCell::new(
                                    ({
                                        std_chrono_year_month_day::year(LvalueRef::bind(
                                            (a).clone(),
                                        ))
                                    })
                                ))
                            );
                            operator_add_48(
                                LvalueRef::bind(__tmp_158.as_pointer()),
                                LvalueRef::bind((n).clone()),
                            )
                        })
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_159 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month_day::month(LvalueRef::bind((a).clone()),) })
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_160 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month_day::day(LvalueRef::bind((a).clone()),) })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_55(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_162: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_161: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_161,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_161.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_162 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_53(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_161.as_pointer()),
            )
        })
    };
}
pub fn operator_sub_56(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_164: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_163: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_163,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_163.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_164 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_54(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_163.as_pointer()),
            )
        })
    };
}
impl std_chrono_year_month_day {
    pub fn operator_add_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = ({
            operator_add_53(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        });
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
        let __rhs = ({
            operator_sub_55(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        });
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
        let __rhs = ({
            operator_add_54(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        });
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
        let __rhs = ({
            operator_sub_56(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        });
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
        return this.with(|__s| __s.year_);
    }
    pub fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.const_cast();
        return ({ std_chrono_month_day_last::month(LvalueRef::bind(field_ptr!(this, last_))) });
    }
    pub fn month_day_last(this: LvalueRef<Const<Self>>) -> std_chrono_month_day_last {
        let this = this.const_cast();
        return this.with(|__s| __s.last_);
    }
    pub fn day(this: LvalueRef<Const<Self>>) -> std_chrono_day {
        let this = this.const_cast();
        return {
            temporary!(__tmp_165: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_day> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_day::constructor_2(
                    __v.as_pointer(),
                    ({
                        temporary!(
                            __tmp_165 = Rc::new(RefCell::new(
                                ({
                                    std_chrono_month_day_last::month(LvalueRef::bind(field_ptr!(
                                        this, last_
                                    )))
                                })
                            ))
                        );
                        std_chrono_year_month_day::__last(
                            LvalueRef::bind(field_ptr!(this, year_)),
                            LvalueRef::bind(__tmp_165.as_pointer()),
                        )
                    }),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }    pub fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.const_cast();
        return {
            temporary!(__tmp_167: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_168: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_166: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_166, std_chrono_year_month_day::constructor_2(__tmp_166.as_pointer(), LvalueRef::bind(field_ptr!(this , year_) ), LvalueRef::bind(temporary!(__tmp_167 = Rc::new(RefCell::new(( { std_chrono_month_day_last::month ( LvalueRef::bind(field_ptr!(this , last_) ) , ) } ) ))) ), LvalueRef::bind(temporary!(__tmp_168 = Rc::new(RefCell::new(( { std_chrono_year_month_day_last::day ( LvalueRef::bind(this.clone()) , ) } ) ))) )) )) , )
            })
        };
    }
    pub fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____11(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.const_cast();
        return {
            temporary!(__tmp_170: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_169: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_169 = Rc::new(RefCell::new(( { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_170 = Rc::new(RefCell::new(( { std_chrono_year_month_day_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind((this ).clone()) , ) } ) )))) , ) } ) ))) )) ;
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
            ({
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, year_)),
                    LvalueRef::bind(field_ptr!(other, year_)),
                )
            })
        } else {
            ({
                std_chrono_month_day_last::operator_cmp(
                    LvalueRef::bind(field_ptr!(this, last_)),
                    LvalueRef::bind(field_ptr!(other, last_)),
                )
            })
        };
    }
}
impl std_chrono_year_month_day {}
pub fn operator_add_57(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_172: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_173: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_171: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_171,
                std_chrono_year_month::constructor_2(
                    __tmp_171.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_172 = Rc::new(RefCell::new(
                            ({
                                std_chrono_year_month_day_last::year(LvalueRef::bind((a).clone()))
                            })
                        ))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_173 = Rc::new(RefCell::new(
                            ({
                                std_chrono_year_month_day_last::month(LvalueRef::bind((a).clone()))
                            })
                        ))
                    ))
                )
            );
            operator_add_49(
                LvalueRef::bind(__tmp_171.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        })
    }));
    return {
        temporary!(__tmp_174: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_176: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_175: Value<std_chrono_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_174 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()),) })
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_175,
                    std_chrono_month_day_last::constructor_1(
                        __tmp_175.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_176 = Rc::new(RefCell::new(
                                ({
                                    std_chrono_year_month::month(LvalueRef::bind(m.as_pointer()))
                                })
                            ))
                        ))
                    )
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_58(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_178: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_177: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_180: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_179: Value<std_chrono_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_177 = Rc::new(RefCell::new(
                        ({
                            temporary!(
                                __tmp_178 = Rc::new(RefCell::new(
                                    ({
                                        std_chrono_year_month_day_last::year(LvalueRef::bind(
                                            (a).clone(),
                                        ))
                                    })
                                ))
                            );
                            operator_add_48(
                                LvalueRef::bind(__tmp_178.as_pointer()),
                                LvalueRef::bind((n).clone()),
                            )
                        })
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_179,
                    std_chrono_month_day_last::constructor_1(
                        __tmp_179.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_180 = Rc::new(RefCell::new(
                                ({
                                    std_chrono_year_month_day_last::month(LvalueRef::bind(
                                        (a).clone(),
                                    ))
                                })
                            ))
                        ))
                    )
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_59(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_182: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_181: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_181,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_181.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_182 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_57(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_181.as_pointer()),
            )
        })
    };
}
pub fn operator_sub_60(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_184: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_183: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_183,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_183.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_184 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_58(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_183.as_pointer()),
            )
        })
    };
}
impl std_chrono_year_month_day_last {
    pub fn operator_add_assign_2(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = ({
            operator_add_57(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        });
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
        let __rhs = ({
            operator_sub_59(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        });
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
        let __rhs = ({
            operator_add_58(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        });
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
        let __rhs = ({
            operator_sub_60(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        });
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_div_61(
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
pub fn operator_div_62(a: LvalueRef<Const<std_chrono_year>>, mut b: i32) -> std_chrono_year_month {
    let a = a.const_cast();
    return {
        temporary!(__tmp_185: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(temporary!(
                    __tmp_185,
                    std_chrono_month::constructor_2(__tmp_185.as_pointer(), (b as u32))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_div_63(
    a: LvalueRef<Const<std_chrono_year_month>>,
    mut b: i32,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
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
                    __tmp_186 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month::year(LvalueRef::bind((a).clone()),) })
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_187 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month::month(LvalueRef::bind((a).clone()),) })
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_188,
                    std_chrono_day::constructor_2(__tmp_188.as_pointer(), (b as u32))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_div_64(
    a: LvalueRef<Const<std_chrono_year_month>>,
    mut _a1: std_chrono_last_spec,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    return {
        temporary!(__tmp_189: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_191: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_190: Value<std_chrono_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_189 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month::year(LvalueRef::bind((a).clone()),) })
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_190,
                    std_chrono_month_day_last::constructor_1(
                        __tmp_190.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_191 = Rc::new(RefCell::new(
                                ({ std_chrono_year_month::month(LvalueRef::bind((a).clone()),) })
                            ))
                        ))
                    )
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn __fractional_width_65(mut den: i64) -> u32 {
    let mut twos: u32 = 0_u32;
    let mut fives: u32 = 0_u32;
    'loop_: while ((den % 2_i64) == 0_i64) {
        'for_body: {
            twos.prefix_inc();
        }
        den /= 2_i64;
    }
    'loop_: while ((den % 5_i64) == 0_i64) {
        'for_body: {
            fives.prefix_inc();
        }
        den /= 5_i64;
    }
    let mut width: u32 = if (twos > fives) { twos } else { fives };
    return if (den != 1_i64) {
        6_u32
    } else {
        if (width > 18_u32) { 18_u32 } else { width }
    };
}
pub fn __pow10_66(mut n: u32) -> i64 {
    let mut value: i64 = 1_i64;
    'loop_: while (n != 0_u32) {
        'for_body: {
            value *= 10_i64;
        }
        n.prefix_dec();
    }
    return value;
}
libcc2rs::shared_static!(
    pub static fractional_width_67: Value<u32> =
        Rc::new(RefCell::new(({ __fractional_width_65((1000 as i64)) })));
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
        field!(this, negative_).write({ temporary!(__tmp_192: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));libcc2rs::is_lt((( { temporary!(__tmp_192 = Rc::new(RefCell::new(( { std_chrono_duration_long__std_ratio_1__1000__::zero ( ) } ) ))); operator_cmp_27 ( LvalueRef ::bind ( d .as_pointer() ) , LvalueRef ::bind ( __tmp_192.as_pointer() ) , ) } ) )) } );
        field!(this, hours_).write({ temporary!(__tmp_193: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_193 = Rc::new(RefCell::new(( { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( { (*d.borrow())  } , ) } ) ))); duration_cast_12 ( LvalueRef ::bind ( __tmp_193.as_pointer() ) , ) } ) } );
        field!(this, minutes_).write({ temporary!(__tmp_195: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_194: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_194 = Rc::new(RefCell::new(( { temporary!(__tmp_195 = Rc::new(RefCell::new(( { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( { (*d.borrow())  } , ) } ) ))); operator_sub_20 ( LvalueRef ::bind ( __tmp_195.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , hours_) ) , ) } ) ))); duration_cast_13 ( LvalueRef ::bind ( __tmp_194.as_pointer() ) , ) } ) } );
        field!(this, seconds_).write({ temporary!(__tmp_198: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_197: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_196: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_196 = Rc::new(RefCell::new(( { temporary!(__tmp_197 = Rc::new(RefCell::new(( { temporary!(__tmp_198 = Rc::new(RefCell::new(( { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( { (*d.borrow())  } , ) } ) ))); operator_sub_20 ( LvalueRef ::bind ( __tmp_198.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , hours_) ) , ) } ) ))); operator_sub_21 ( LvalueRef ::bind ( __tmp_197.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , minutes_) ) , ) } ) ))); duration_cast_14 ( LvalueRef ::bind ( __tmp_196.as_pointer() ) , ) } ) } );
        field!(this, subseconds_).write({ temporary!(__tmp_202: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_201: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_200: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_199: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_199 = Rc::new(RefCell::new(( { temporary!(__tmp_200 = Rc::new(RefCell::new(( { temporary!(__tmp_201 = Rc::new(RefCell::new(( { temporary!(__tmp_202 = Rc::new(RefCell::new(( { std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::__abs ( { (*d.borrow())  } , ) } ) ))); operator_sub_20 ( LvalueRef ::bind ( __tmp_202.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , hours_) ) , ) } ) ))); operator_sub_21 ( LvalueRef ::bind ( __tmp_201.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , minutes_) ) , ) } ) ))); operator_sub_22 ( LvalueRef ::bind ( __tmp_200.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , seconds_) ) , ) } ) ))); duration_cast_15 ( LvalueRef ::bind ( __tmp_199.as_pointer() ) , ) } ) } );
    }
    pub fn hours(this: LvalueRef<Const<Self>>) -> std_chrono_duration_long__std_ratio_3600__1__ {
        let this = this.const_cast();
        return this.with(|__s| __s.hours_);
    }
    pub fn minutes(this: LvalueRef<Const<Self>>) -> std_chrono_duration_long__std_ratio_60__1__ {
        let this = this.const_cast();
        return this.with(|__s| __s.minutes_);
    }
    pub fn seconds(this: LvalueRef<Const<Self>>) -> std_chrono_duration_long__std_ratio_1__1__ {
        let this = this.const_cast();
        return this.with(|__s| __s.seconds_);
    }
    pub fn subseconds(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1000__ {
        let this = this.const_cast();
        return this.with(|__s| __s.subseconds_);
    }
    fn __abs(
        mut d: std_chrono_duration_long__std_ratio_1__1000__,
    ) -> std_chrono_duration_long__std_ratio_1__1000__ {
        {
            return ({ abs_32(d) });
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static February_69: Value<std_chrono_month> = Rc::new(RefCell::new({
        let __v: Value<std_chrono_month> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_month::constructor_2(__v.as_pointer(), 2_u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
libcc2rs::shared_static!(
    pub static Thursday_70: Value<std_chrono_weekday> = Rc::new(RefCell::new({
        let __v: Value<std_chrono_weekday> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_weekday::constructor_2(__v.as_pointer(), 4_u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn operator_literal_y_71(mut n: u64) -> std_chrono_year {
    return {
        let __v: Value<std_chrono_year> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_year::constructor_2(__v.as_pointer(), (n as i32));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let d: Value<std_chrono_year_month_day> = Rc::new(RefCell::new({
        temporary!(__tmp_204: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_203: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_203 = Rc::new(RefCell::new(
                    ({
                        temporary!(
                            __tmp_204 =
                                Rc::new(RefCell::new(({ operator_literal_y_71(2024_u64,) })))
                        );
                        operator_div_62(LvalueRef::bind(__tmp_204.as_pointer()), 2)
                    })
                ))
            );
            operator_div_63(LvalueRef::bind(__tmp_203.as_pointer()), 29)
        })
    }));
    let s : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(( { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(d .as_pointer() ) , ) } ) )) ;
    {
        temporary!(__tmp_205: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%ld %d\n",
            (({
                std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(temporary!(
                    __tmp_205 = Rc::new(RefCell::new(
                        ({
                            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(s .as_pointer() ) , )
                        })
                    ))
                )))
            }) as i64),
            (({ std_chrono_year_month_day::ok(LvalueRef::bind(d.as_pointer()),) }) as i32)
        )
    };
    object!(e, (std_chrono_year_month_day), |e| {
        temporary!(__tmp_208: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_207: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_206: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_chrono_year_month_day::constructor_3(
            e.clone(),
            LvalueRef::bind(temporary!(
                __tmp_206 = Rc::new(RefCell::new(
                    ({
                        temporary!(
                            __tmp_207,
                            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                                __tmp_207.as_pointer(),
                                LvalueRef::bind(temporary!(__tmp_208 = Rc::new(RefCell::new(366))))
                            )
                        );
                        operator_add_34(
                            LvalueRef::bind(s.as_pointer()),
                            LvalueRef::bind(__tmp_207.as_pointer()),
                        )
                    })
                ))
            )),
        )
    });
    {
        temporary!(__tmp_209: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_210: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_211: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_212: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d-%u-%u %u\n",
            ({
                std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                    __tmp_209 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month_day::year(LvalueRef::bind(e.as_pointer()),) })
                    ))
                )))
            }),
            ({
                std_chrono_month::to_u32(LvalueRef::bind(temporary!(
                    __tmp_210 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month_day::month(LvalueRef::bind(e.as_pointer()),) })
                    ))
                )))
            }),
            ({
                std_chrono_day::to_u32(LvalueRef::bind(temporary!(
                    __tmp_211 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month_day::day(LvalueRef::bind(e.as_pointer()),) })
                    ))
                )))
            }),
            ({
                std_chrono_weekday::c_encoding(LvalueRef::bind(temporary!(
                    __tmp_212,
                    std_chrono_weekday::constructor_3(
                        __tmp_212.as_pointer(),
                        LvalueRef::bind(s.as_pointer())
                    )
                )))
            })
        )
    };
    let l: Value<std_chrono_year_month_day_last> = Rc::new(RefCell::new({
        temporary!(__tmp_214: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_213: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_213 = Rc::new(RefCell::new(
                    ({
                        temporary!(
                            __tmp_214 =
                                Rc::new(RefCell::new(({ operator_literal_y_71(2023_u64,) })))
                        );
                        operator_div_61(
                            LvalueRef::bind(__tmp_214.as_pointer()),
                            LvalueRef::bind(February_69.with(|v| v.as_pointer())),
                        )
                    })
                ))
            );
            operator_div_64(
                LvalueRef::bind(__tmp_213.as_pointer()),
                last_47.with(|rc| *rc.borrow()),
            )
        })
    }));
    {
        temporary!(__tmp_215: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_216: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_217: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%u %d %d\n",
            ({
                std_chrono_day::to_u32(LvalueRef::bind(temporary!(
                    __tmp_215 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month_day_last::day(LvalueRef::bind(l.as_pointer()),) })
                    ))
                )))
            }),
            (libcc2rs::is_gt(
                ({
                    temporary!(
                        __tmp_216,
                        std_chrono_year_month_day::constructor_5(
                            __tmp_216.as_pointer(),
                            LvalueRef::bind(l.as_pointer())
                        )
                    );
                    std_chrono_year_month_day::operator_cmp(
                        LvalueRef::bind(d.as_pointer()),
                        LvalueRef::bind(__tmp_216.as_pointer()),
                    )
                })
            ) as i32),
            (({
                std_chrono_weekday::operator_eq(
                    LvalueRef::bind(temporary!(
                        __tmp_217,
                        std_chrono_weekday::constructor_3(
                            __tmp_217.as_pointer(),
                            LvalueRef::bind(s.as_pointer())
                        )
                    )),
                    LvalueRef::bind(Thursday_70.with(|v| v.as_pointer())),
                )
            }) as i32)
        )
    };
    object!(
        h,
        (std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___),
        |h| {
            temporary!(__tmp_218: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_219: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::constructor_2(
                h.clone(),
                ({
                    temporary!(
                        __tmp_218 = Rc::new(RefCell::new(({ operator_literal_s_42(3723_u64,) })))
                    );
                    temporary!(
                        __tmp_219 = Rc::new(RefCell::new(({ operator_literal_ms_44(5_u64,) })))
                    );
                    operator_add_17(
                        LvalueRef::bind(__tmp_218.as_pointer()),
                        LvalueRef::bind(__tmp_219.as_pointer()),
                    )
                }),
            )
        }
    );
    {
        temporary!(__tmp_220: Value<std_chrono_duration_long__std_ratio_3600__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_221: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_222: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_223: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%ld %ld %ld %ld\n",
            (({
                std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(temporary!(
                    __tmp_220 = Rc::new(RefCell::new(
                        ({
                            std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::hours ( LvalueRef::bind(h .as_pointer() ) , )
                        })
                    ))
                )))
            }) as i64),
            (({
                std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(temporary!(
                    __tmp_221 = Rc::new(RefCell::new(
                        ({
                            std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::minutes ( LvalueRef::bind(h .as_pointer() ) , )
                        })
                    ))
                )))
            }) as i64),
            (({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_222 = Rc::new(RefCell::new(
                        ({
                            std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::seconds ( LvalueRef::bind(h .as_pointer() ) , )
                        })
                    ))
                )))
            }) as i64),
            (({
                std_chrono_duration_long__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_223 = Rc::new(RefCell::new(
                        ({
                            std_chrono_hh_mm_ss_std_chrono_duration_long__std_ratio_1__1000___::subseconds ( LvalueRef::bind(h .as_pointer() ) , )
                        })
                    ))
                )))
            }) as i64)
        )
    };
    let t : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_225: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_224: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_224, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__tmp_224.as_pointer(), LvalueRef::bind(temporary!(__tmp_225 = Rc::new(RefCell::new(( { operator_literal_s_42 ( 100000_u64 , ) } ) ))) )) ); floor_33 ( LvalueRef ::bind ( __tmp_224.as_pointer() ) , ) } ) } )) ;
    {
        temporary!(__tmp_226: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_228: Value<std_chrono_duration_long__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_227: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%ld %ld\n",
            (({
                std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(temporary!(
                    __tmp_226 = Rc::new(RefCell::new(
                        ({
                            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(t .as_pointer() ) , )
                        })
                    ))
                )))
            }) as i64),
            (({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_227 = Rc::new(RefCell::new(
                        ({
                            temporary!(
                                __tmp_228 =
                                    Rc::new(RefCell::new(({ operator_literal_ms_44(1500_u64,) })))
                            );
                            round_31(LvalueRef::bind(__tmp_228.as_pointer()))
                        })
                    ))
                )))
            }) as i64)
        )
    };
    let m: Value<std_chrono_year_month_day> = Rc::new(RefCell::new({
        temporary!(__tmp_230: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_229: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_229,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                    __tmp_229.as_pointer(),
                    LvalueRef::bind(temporary!(__tmp_230 = Rc::new(RefCell::new(12))))
                )
            );
            operator_add_53(
                LvalueRef::bind(d.as_pointer()),
                LvalueRef::bind(__tmp_229.as_pointer()),
            )
        })
    }));
    {
        temporary!(__tmp_231: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            ({
                std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                    __tmp_231 = Rc::new(RefCell::new(
                        ({ std_chrono_year_month_day::year(LvalueRef::bind(m.as_pointer()),) })
                    ))
                )))
            }),
            (({ std_chrono_year_month_day::ok(LvalueRef::bind(m.as_pointer()),) }) as i32)
        )
    };
    let p : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(( { std_chrono_system_clock::from_time_t ( (1000 as ::libc::time_t) , ) } ) )) ;
    {
        temporary!(__tmp_233: Value<std_chrono_duration_long__std_ratio_3600__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_232: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_235: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_234: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%ld %d\n",
            (({
                temporary!(
                    __tmp_232 = Rc::new(RefCell::new(
                        ({
                            temporary!(
                                __tmp_233 =
                                    Rc::new(RefCell::new(({ operator_literal_h_40(1_u64,) })))
                            );
                            operator_add_35(
                                LvalueRef::bind(p.as_pointer()),
                                LvalueRef::bind(__tmp_233.as_pointer()),
                            )
                        })
                    ))
                );
                std_chrono_system_clock::to_time_t(LvalueRef::bind(__tmp_232.as_pointer()))
            }) as i64),
            (libcc2rs::is_lt(
                ({
                    temporary!(
                        __tmp_234 = Rc::new(RefCell::new(
                            ({
                                temporary!(
                                    __tmp_235 =
                                        Rc::new(RefCell::new(({ operator_literal_ns_45(1_u64,) })))
                                );
                                operator_add_36(
                                    LvalueRef::bind(p.as_pointer()),
                                    LvalueRef::bind(__tmp_235.as_pointer()),
                                )
                            })
                        ))
                    );
                    operator_cmp_37(
                        LvalueRef::bind(p.as_pointer()),
                        LvalueRef::bind(__tmp_234.as_pointer()),
                    )
                })
            ) as i32)
        )
    };
    let mi: Value<std_chrono_duration_long__std_ratio_60__1__> =
        Rc::new(RefCell::new(({ operator_literal_min_41(90_u64) })));
    {
        temporary!(__tmp_238: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_237: Value<std_chrono_duration_long__std_ratio_3600__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_236: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_236,
                std_chrono_duration_long__std_ratio_60__1__::constructor_4_3(
                    __tmp_236.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_237,
                        std_chrono_duration_long__std_ratio_3600__1__::constructor_3_2(
                            __tmp_237.as_pointer(),
                            LvalueRef::bind(temporary!(__tmp_238 = Rc::new(RefCell::new(1))))
                        )
                    ))
                )
            );
            std_chrono_duration_long__std_ratio_60__1__::operator_rem_assign_18_long(
                LvalueRef::bind(mi.as_pointer()),
                LvalueRef::bind(__tmp_236.as_pointer()),
            )
        })
    };
    printf!(
        b"%ld\n",
        (({ std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(mi.as_pointer()),) })
            as i64)
    );
    {
        temporary!(__tmp_240: Value<std_chrono_duration_long_double__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_239: Value<std_chrono_duration_double__std_ratio_1__1000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ((({
                std_chrono_duration_double__std_ratio_1__1000__::count(LvalueRef::bind(temporary!(
                    __tmp_239,
                    std_chrono_duration_double__std_ratio_1__1000__::constructor_4_2(
                        __tmp_239.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_240 =
                                Rc::new(RefCell::new(({ operator_literal_s_43(1.5_f64,) })))
                        ))
                    )
                )))
            }) == 1500_f64) as i32)
        )
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
libcc2rs::foreign_struct!(__pthread_cond_s);
libcc2rs::foreign_struct!(__atomic_wide_counter);
libcc2rs::foreign_struct!(anon_46);
pub fn __cpp2rust_init_globals() {
    let _ = is_steady_39.with(|_| ());
    let _ = last_47.with(|_| ());
    let _ = fractional_width_67.with(|_| ());
    let _ = February_69.with(|_| ());
    let _ = Thursday_70.with(|_| ());
}
