extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
libcc2rs::shared_static!(
    pub static memory_order_seq_cst_0: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_seq_cst));
);
pub fn __cpp2rust_clear_padding_1(value: LvalueRef<S>) {
    let value = value.as_pointer();
    {
        let _ = (value).clone();
    };
}
impl std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<S>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_S_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_object_S_,
}
impl std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> S {
        let this = this.const_cast();
        let value: Value<S> = Rc::new(RefCell::new(
            *({
                std___cpp2rust_atomic_object_S_::__object(LvalueRef::bind(field_ptr!(this, __base)))
            })
            .upgrade()
            .deref(),
        ));
        (value.as_pointer()).write(::libcc2rs::atomic_load({
            std___cpp2rust_atomic_object_S_::__object(LvalueRef::bind(field_ptr!(this, __base)))
        }));
        return *value.borrow();
    }
    pub fn compare_exchange_strong_8(
        this: LvalueRef<Const<Self>>,
        expected: LvalueRef<S>,
        desired: S,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = this.const_cast();
        let expected = expected.as_pointer();
        let desired: Value<S> = Rc::new(RefCell::new(desired));
        {
            __cpp2rust_clear_padding_1(LvalueRef::bind((expected).clone()))
        };
        {
            __cpp2rust_clear_padding_1(LvalueRef::bind(desired.as_pointer()))
        };
        {
            return ::libcc2rs::atomic_compare_exchange(
                {
                    std___cpp2rust_atomic_object_S_::__object(LvalueRef::bind(field_ptr!(
                        this, __base
                    )))
                },
                (expected).clone(),
                (desired.as_pointer()).read(),
                ::libcc2rs::atomic_same_bytes,
            );
        }
        let found: Value<S> = Rc::new(RefCell::new(expected.read()));
        'loop_: while !(::libcc2rs::atomic_compare_exchange(
            {
                std___cpp2rust_atomic_object_S_::__object(LvalueRef::bind(field_ptr!(this, __base)))
            },
            found.as_pointer(),
            (desired.as_pointer()).read(),
            ::libcc2rs::atomic_same_bytes,
        )) {
            let value: Value<S> = Rc::new(RefCell::new(*found.borrow()));
            {
                __cpp2rust_clear_padding_1(LvalueRef::bind(value.as_pointer()))
            };
            if ((value.as_pointer()).to_any()).memcmp(&((expected).to_any()), 4usize) != 0 {
                {
                    let mut __tmp_0 = { (expected).to_any() };
                    (__tmp_0).memcpy(&((found.as_pointer()).to_any()), 4usize);
                    (__tmp_0).clone()
                };
                return false;
            }
        }
        return true;
    }
    pub fn compare_exchange_weak_10(
        this: LvalueRef<Const<Self>>,
        expected: LvalueRef<S>,
        mut desired: S,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = this.const_cast();
        let expected = expected.as_pointer();
        return {
            std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::compare_exchange_strong_8 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (expected ).clone() ) , desired , memory_order_seq_cst_0 .with(|rc| *rc.borrow()) , )
        };
    }
}
impl Default for std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__ {
                __base: <std___cpp2rust_atomic_object_S_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<S>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_reference_S_::constructor_1(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_reference_S_,
}
impl std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__ {
    pub fn compare_exchange_strong_8(
        this: LvalueRef<Const<Self>>,
        expected: LvalueRef<S>,
        desired: S,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = this.const_cast();
        let expected = expected.as_pointer();
        let desired: Value<S> = Rc::new(RefCell::new(desired));
        {
            __cpp2rust_clear_padding_1(LvalueRef::bind((expected).clone()))
        };
        {
            __cpp2rust_clear_padding_1(LvalueRef::bind(desired.as_pointer()))
        };
        {}
        let found: Value<S> = Rc::new(RefCell::new(expected.read()));
        'loop_: while !(::libcc2rs::atomic_compare_exchange(
            {
                std___cpp2rust_atomic_reference_S_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            },
            found.as_pointer(),
            (desired.as_pointer()).read(),
            ::libcc2rs::atomic_same_bytes,
        )) {
            let value: Value<S> = Rc::new(RefCell::new(*found.borrow()));
            {
                __cpp2rust_clear_padding_1(LvalueRef::bind(value.as_pointer()))
            };
            if ((value.as_pointer()).to_any()).memcmp(&((expected).to_any()), 4usize) != 0 {
                {
                    let mut __tmp_1 = { (expected).to_any() };
                    (__tmp_1).memcpy(&((found.as_pointer()).to_any()), 4usize);
                    (__tmp_1).clone()
                };
                return false;
            }
        }
        return true;
    }
}
libcc2rs::shared_static!(
    static __refers_4: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_atomic_object_S_ {
    #[offset(0)]
    #[byte_size(4)]
    value_: S,
}
impl std___cpp2rust_atomic_object_S_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<S>) {
        let value = value.as_pointer();
        field!(this, value_).write(value.read());
        {
            {
                __cpp2rust_clear_padding_1(LvalueRef::bind(field_ptr!(this, value_)))
            };
        }
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<S> {
        let this = this.const_cast();
        return field_ptr!(this, value_);
    }
}
impl Default for std___cpp2rust_atomic_object_S_ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_object_S_ {
                value_: <S>::default(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_atomic_S_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__,
}
impl std_atomic_S_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: S) {
        let value: Value<S> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
}
impl Default for std_atomic_S_ {
    fn default() -> Self {
        {
            std_atomic_S_ {
                __base: <std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__>::default(
                ),
            }
        }
    }
}
libcc2rs::shared_static!(
    static __refers_5: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_reference_S_ {
    #[offset(0)]
    #[byte_size(8)]
    object_: Ptr<S>,
}
impl std___cpp2rust_atomic_reference_S_ {
    fn constructor_1(this: Ptr<Self>, object: LvalueRef<S>) {
        let object = object.as_pointer();
        field!(this, object_).write((object).clone());
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<S> {
        let this = this.const_cast();
        return ::libcc2rs::VolatileAccess::new().get({ field!(this, object_).cloned() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_atomic_ref_S_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__,
}
impl std_atomic_ref_S_ {
    pub fn constructor_1(this: Ptr<Self>, object: LvalueRef<S>) {
        let object = object.as_pointer();
        std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind((object).clone()),
        );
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
libcc2rs::shared_static!(
    pub static num_7: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
libcc2rs::shared_static!(
    pub static den_9: Value<i64> = Rc::new(RefCell::new((1000000000 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__1000000000_ {}
libcc2rs::shared_static!(
    pub static num_11: Value<i64> =
        Rc::new(RefCell::new((1000000000_i64 * (1 as i64)) / (1 as i64)));
);
libcc2rs::shared_static!(
    pub static den_12: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1000000000__1_ {}
libcc2rs::shared_static!(
    pub static num_13: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
libcc2rs::shared_static!(
    pub static den_14: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__1_ {}
libcc2rs::shared_static!(
    pub static num_15: Value<i64> = Rc::new(RefCell::new((60_i64 * (1 as i64)) / (1 as i64)));
);
libcc2rs::shared_static!(
    pub static den_16: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_60__1_ {}
libcc2rs::shared_static!(
    pub static num_17: Value<i64> = Rc::new(RefCell::new((3600_i64 * (1 as i64)) / (1 as i64)));
);
libcc2rs::shared_static!(
    pub static den_18: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_3600__1_ {}
libcc2rs::shared_static!(
    pub static num_19: Value<i64> = Rc::new(RefCell::new((86400_i64 * (1 as i64)) / (1 as i64)));
);
libcc2rs::shared_static!(
    pub static den_20: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_86400__1_ {}
libcc2rs::shared_static!(
    pub static __is_ratio_v_21: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __is_ratio_v_22: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __is_ratio_v_23: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __is_ratio_v_24: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __is_ratio_v_25: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __is_ratio_v_26: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __is_ratio_v_27: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __is_ratio_v_28: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __is_ratio_v_29: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __is_ratio_v_30: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __is_ratio_v_31: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __is_ratio_v_32: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __is_ratio_v_33: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static ratio_less_v_34: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static ratio_less_v_36: Value<bool> = Rc::new(RefCell::new(false));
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
        field!(this, count_).write({ temporary!(__tmp_2: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(  { duration_cast_38 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
            temporary!(__tmp_3: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_3 =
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
        field!(this, count_).write({ temporary!(__tmp_4: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { duration_cast_39 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_5: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(  { duration_cast_40 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_6: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(  { duration_cast_41 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
            temporary!(__tmp_7: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_7 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::zero() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn min() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_8: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_8 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::min() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn max() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_9: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_9 =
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
        field!(this, count_).write({ temporary!(__tmp_10: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(temporary!(__tmp_10 = Rc::new(RefCell::new(  { duration_cast_42 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
    pub fn zero() -> std_chrono_duration_long__std_ratio_86400__1__ {
        return {
            temporary!(__tmp_11: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_11 =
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
pub struct std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, since_epoch_).write(  { std_chrono_duration_long__std_ratio_1__1000000000__::zero ( ) }   ); } pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return field!(this , since_epoch_).read() ;
} }
libcc2rs::shared_static!(
    pub static treat_as_floating_point_v_43: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static treat_as_floating_point_v_44: Value<bool> = Rc::new(RefCell::new(false));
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
pub fn duration_cast_45(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_12: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_12 = Rc::new(RefCell::new(if (1000000000 as i64) == 1_i64 {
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
pub fn duration_cast_38(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_13: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_13 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_42(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_14: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_14 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_39(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_15: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_15 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_40(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_16: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_16 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_46(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_17: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_17 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1000000000__::count(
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
pub fn duration_cast_41(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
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
                    __tmp_18 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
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
pub fn operator_add_47(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_20: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_19 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_20 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_21 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_sub_48(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_23: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_22 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_23 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_24 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_cmp_49(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_25: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_25 = Rc::new(RefCell::new(a.read()))
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_26 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_50(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_27: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_27 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_28 = Rc::new(RefCell::new(b.read()))),
                ))
            }),
        ))
    };
}
pub fn operator_cmp_51(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_29: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_29 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(
                        __tmp_30,
                        std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(
                            __tmp_30.as_pointer(),
                            LvalueRef::bind((b).clone())
                        )
                    ),
                ))
            }),
        ))
    };
}
pub fn ceil_52(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        duration_cast_38(LvalueRef::bind((d).clone()))
    }));
    if libcc2rs::is_lt({
        operator_cmp_51(
            LvalueRef::bind(t.as_pointer()),
            LvalueRef::bind((d).clone()),
        )
    }) {
        return {
            temporary!(__tmp_31: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_31 = Rc::new(RefCell::new(
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(t.as_pointer()),
                                )
                            }) + 1_i64
                        ))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    return *t.borrow();
}pub fn operator_add_53 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_33: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(  { temporary!(__tmp_33 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_add_47 ( LvalueRef ::bind ( __tmp_33.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_54(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_34: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_34 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_35 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_sub_48(
                LvalueRef::bind(__tmp_34.as_pointer()),
                LvalueRef::bind(__tmp_35.as_pointer()),
            )
        }
    };
}
pub fn operator_cmp_55(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_36: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_36 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_37 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_cmp_50(
                LvalueRef::bind(__tmp_36.as_pointer()),
                LvalueRef::bind(__tmp_37.as_pointer()),
            )
        }
    };
}
pub fn __read_clock_56(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let time: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_38 = { time.as_pointer() };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw(id)) {
            Ok(__ts) => {
                (__tmp_38).with_mut(|__t| {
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
        temporary!(__tmp_39: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_39 = Rc::new(RefCell::new(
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
libcc2rs::shared_static!(
    pub static is_steady_57: Value<bool> = Rc::new(RefCell::new(false));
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
            temporary!(__tmp_40: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_40 = Rc::new(RefCell::new(  { __read_clock_56 ( libc::CLOCK_REALTIME , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t = t.const_cast();
        return {
            temporary!(__tmp_42: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_41: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_41 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_42 = Rc::new(RefCell::new({
                                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , )
                            }))
                        );
                        duration_cast_45(LvalueRef::bind(__tmp_42.as_pointer()))
                    }))
                )))
            }) as ::libc::time_t
        };
    }    pub fn from_time_t ( t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let t: Value<::libc::time_t> = Rc::new(RefCell::new(t));
        return {
            temporary!(__tmp_44: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_43: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_43, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_43.as_pointer(), LvalueRef::bind(temporary!(__tmp_44, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_44.as_pointer(), LvalueRef::bind((t .as_pointer() ).reinterpret_cast::<i64 >() )) ) )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
libcc2rs::shared_static!(
    pub static is_steady_58: Value<bool> = Rc::new(RefCell::new(true));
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
            temporary!(__tmp_45: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(  { __read_clock_56 ( libc::CLOCK_MONOTONIC , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
libcc2rs::shared_static!(
    pub static in_place_index_59: Value<std_in_place_index_t_0_> =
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_60 {
    #[offset(0)]
    pub __low: u32,
    #[offset(4)]
    pub __high: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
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
    pub fn __value32(this: Ptr<Self>) -> Ptr<anon_60> {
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
pub fn __invoke_61(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call()
        };
        return;
    }
}
pub fn __invoke_62(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call()
        };
        return;
    }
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
pub struct std___cpp2rust_indices__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple__ {}
impl std_tuple__ {
    pub fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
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
#[derive(CppRecord, Memberwise)]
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_logic_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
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
                LvalueRef::bind(({ generic_category_64() }).const_cast()),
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
                category_: (({ generic_category_64() }).const_cast()),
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
                LvalueRef::bind(({ system_category_65() }).const_cast()),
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
                category_: (({ system_category_65() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_66(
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
            temporary!(__tmp_46: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_46 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_66(
                    LvalueRef::bind(__tmp_46.as_pointer()),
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
                    LvalueRef::bind(({ generic_category_64() }).const_cast()),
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
pub fn generic_category_64() -> LvalueRef<Const<std_error_category>> {
    let _ = category_67.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_67.with(|v| v.as_pointer()), __base));
}
pub fn system_category_65() -> LvalueRef<Const<std_error_category>> {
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
            temporary!(__tmp_47: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_47, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_47.as_pointer(),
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
            temporary!(__tmp_49: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_48: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_48 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_49, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_49.as_pointer(),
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
            temporary!(__tmp_50: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_50 = Rc::new(RefCell::new({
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
            temporary!(__tmp_51: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_51 = Rc::new(RefCell::new({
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
        const _: () = assert!(8usize > 0_usize, "sizeof(T) > 0");;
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
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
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
        let mut old: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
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
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.as_pointer();
        let mut p: Ptr<std___cpp2rust_thread_main> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_thread_main>::null());
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_thread_main>::null());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn construct(this: Ptr<Self>) {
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
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(field_ptr!(this, data_)),
                (p).clone(),
            )
        };
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_int_>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(  { std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_future_state_int_ ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_future_state_int_ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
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
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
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
        return LvalueRef::bind(field!(this, pointer_).cloned());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_future_state_int_> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, pointer_).cloned()).is_null());
    }
    fn __new_block_40_class_std___cpp2rust_future_state_int_(
        mut p: Ptr<std___cpp2rust_future_state_int_>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(120usize > 0_usize, "sizeof(U) > 0");;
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
    fn __share_43_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std___cpp2rust_future_state_int_>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std___cpp2rust_future_state_int_(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_future_state_int_>,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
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
            temporary!(__tmp_52: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_52,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                            __tmp_52.as_pointer(),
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
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_53: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_53,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                            __tmp_53.as_pointer(),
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
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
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
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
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
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
pub fn make_shared_69(__return: Ptr<std_shared_ptr_std___cpp2rust_future_state_int__>) {
    let mut p: Ptr<std___cpp2rust_future_state_int_> = {
        let __p = Ptr::alloc(<std___cpp2rust_future_state_int_ as ZeroInitialization>::zero_init());
        std___cpp2rust_future_state_int_::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn operator_eq_70(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_future_state_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn __cpp2rust_check_thread_71(mut error: i32) {
    if error != 0 {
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
pub fn __cpp2rust_system_time_72(
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::Timespec {
    let time = time.const_cast();
    let left: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        temporary!(__tmp_55: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_54: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_54 = Rc::new(RefCell::new({
                    temporary!(
                        __tmp_55 = Rc::new(RefCell::new({ std_chrono_steady_clock::now() }))
                    );
                    operator_sub_54(
                        LvalueRef::bind((time).clone()),
                        LvalueRef::bind(__tmp_55.as_pointer()),
                    )
                }))
            );
            duration_cast_46(LvalueRef::bind(__tmp_54.as_pointer()))
        }
    }));
    let ns: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        temporary!(__tmp_57: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_56 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_57 = Rc::new(RefCell::new(  { std_chrono_system_clock::now ( ) }   )))) , )
                }))
            );
            duration_cast_46(LvalueRef::bind(__tmp_56.as_pointer()))
        }
    }));
    if {
        temporary!(__tmp_58: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::is_gt({
            temporary!(
                __tmp_58 = Rc::new(RefCell::new({
                    std_chrono_duration_long__std_ratio_1__1000000000__::zero()
                }))
            );
            operator_cmp_50(
                LvalueRef::bind(left.as_pointer()),
                LvalueRef::bind(__tmp_58.as_pointer()),
            )
        })
    } {
        std_chrono_duration_long__std_ratio_1__1000000000__::operator_add_assign(
            LvalueRef::bind(ns.as_pointer()),
            LvalueRef::bind(left.as_pointer()),
        );
    }
    let result: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    let __rhs = (({
        std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(ns.as_pointer()))
    }) / 1000000000_i64) as ::libc::time_t;
    (*result.borrow_mut()).tv_sec = __rhs;
    let __rhs = ({
        std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(ns.as_pointer()))
    }) % 1000000000_i64;
    (*result.borrow_mut()).tv_nsec = __rhs;
    return (*result.borrow()).clone();
}pub fn __cpp2rust_deadline_73 ( time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let time = time.const_cast();
    return {
        temporary!(__tmp_59: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_59 = Rc::new(RefCell::new({ std_chrono_steady_clock::now() })));
            temporary!(
                __tmp_60 = Rc::new(RefCell::new({ ceil_52(LvalueRef::bind((time).clone()),) }))
            );
            operator_add_53(
                LvalueRef::bind(__tmp_59.as_pointer()),
                LvalueRef::bind(__tmp_60.as_pointer()),
            )
        }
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
        {
            __cpp2rust_check_thread_71(libcc2rs::c_pthread_mutex_lock(field_ptr!(this, mutex_)))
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
        {
            std_unique_lock_std_mutex_::lock(LvalueRef::bind(this.clone()))
        };
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_unique_lock_std_mutex_::check(LvalueRef::bind(this.clone()))
        };
        {
            std_mutex::lock(LvalueRef::bind(field!(this, mutex_).cloned()))
        };
        field!(this, owns_).write(true);
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !(field!(this, owns_).read()) {
            {
                __cpp2rust_check_thread_71(libc::EPERM)
            };
        }
        ({ std_mutex::unlock(LvalueRef::bind(field!(this, mutex_).cloned())) });
        field!(this, owns_).write(false);
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std_mutex> {
        let this = this.as_pointer();
        let mut mutex: Ptr<std_mutex> = field!(this, mutex_).cloned();
        field!(this, mutex_).write(Ptr::<std_mutex>::null());
        field!(this, owns_).write(false);
        return mutex;
    }
    pub fn mutex(this: LvalueRef<Const<Self>>) -> Ptr<std_mutex> {
        let this = this.const_cast();
        return field!(this, mutex_).cloned();
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (field!(this, mutex_).cloned()).is_null() {
            {
                __cpp2rust_check_thread_71(libc::EPERM)
            };
        }
        if field!(this, owns_).read() {
            {
                __cpp2rust_check_thread_71(libc::EDEADLK)
            };
        }
    }
}
impl Destructible for std_unique_lock_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, owns_).read() {
            {
                std_mutex::unlock(LvalueRef::bind(field!(this, mutex_).cloned()))
            };
        }
    }
}
libcc2rs::shared_static!(
    pub static __has_operator_74: Value<bool> =
        Rc::new(RefCell::new((false) || ((!(true)) && (true))));
);
libcc2rs::shared_static!(
    pub static __has_operator_76: Value<bool> =
        Rc::new(RefCell::new((true) || ((!(false)) && (false))));
);
libcc2rs::shared_static!(
    pub static __has_operator_78: Value<bool> =
        Rc::new(RefCell::new((false) || ((!(false)) && (true))));
);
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
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__::__VTABLE_0,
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
pub struct std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ {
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
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__,
                        __base
                    ),
                );
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__, __base))), )
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(field!(_a0, args_).read());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        {
            __invoke_61(RvalueRef::bind(field_ptr!(this, f_)))
        };
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__::__VTABLE_0,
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
pub struct std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ {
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
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__,
                        __base
                    ),
                );
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>(
                    offset_of_field!(
                        std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__, __base))), )
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(field!(_a0, args_).read());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        {
            __invoke_62(RvalueRef::bind(field_ptr!(this, f_)))
        };
    }
}
pub fn __cpp2rust_run_thread_80(mut main: AnyPtr) -> AnyPtr {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(main .reinterpret_cast::<std___cpp2rust_thread_main>() ));
    {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(owner .as_pointer() ) , )
        }))
    };
    return AnyPtr::default();
}
impl std_thread {
    pub fn constructor_2_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        {
            __cpp2rust_check_thread_71 ( libcc2rs::c_pthread_create(   field_ptr!(field_ptr!(this , id_) , thread_)    ,  Ptr::<PthreadAttr>::null()  ,  FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_80)  ,  (  { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) }   ).to_any()  ) , )
        };
        {
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        };
    }
}
impl std_thread {
    pub fn constructor_2_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        {
            __cpp2rust_check_thread_71 ( libcc2rs::c_pthread_create(   field_ptr!(field_ptr!(this , id_) , thread_)    ,  Ptr::<PthreadAttr>::null()  ,  FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_80)  ,  (  { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) }   ).to_any()  ) , )
        };
        {
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        };
    }
}
pub fn operator_eq_81(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return a.thread_ == b.thread_;
}
pub fn operator_cmp_82(mut a: std_thread_id, mut b: std_thread_id) -> libcc2rs::StrongOrdering {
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
        {
            std_thread::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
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
        return !({ operator_eq_81(field!(this, id_).read(), <std_thread_id>::default()) });
    }
    pub fn join(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_check_thread_71(if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
                libcc2rs::c_pthread_join(
                    field!(field!(this, id_), thread_).read(),
                    Ptr::<AnyPtr>::null(),
                )
            } else {
                libc::EINVAL
            })
        };
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn detach(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_check_thread_71(if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
                libcc2rs::c_pthread_detach(field!(field!(this, id_), thread_).read())
            } else {
                libc::EINVAL
            })
        };
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.const_cast();
        return field!(this, id_).read();
    }
    pub fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        return field!(field!(this, id_), thread_).read();
    }
    pub fn hardware_concurrency() -> u32 {
        return (libcc2rs::c_sysconf((84_u32) as i32)) as u32;
    }
}
impl Destructible for std_thread {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_thread>) -> LvalueRef<std_thread> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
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
        libcc2rs::c_pthread_cond_signal(field_ptr!(this, cond_));
    }
    pub fn notify_all(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_cond_broadcast(field_ptr!(this, cond_));
    }
    pub fn wait(this: LvalueRef<Self>, lock: LvalueRef<std_unique_lock_std_mutex_>) {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        libcc2rs::c_pthread_cond_wait(field_ptr!(this, cond_), {
            std_mutex::native_handle(LvalueRef::bind({
                std_unique_lock_std_mutex_::mutex(LvalueRef::bind((lock).clone()))
            }))
        });
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadCond> {
        let this = this.as_pointer();
        return field_ptr!(this, cond_);
    }
    pub fn wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_cv_status {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        let time = time.const_cast();
        let end: Value<libcc2rs::Timespec> = Rc::new(RefCell::new({
            __cpp2rust_system_time_72(LvalueRef::bind((time).clone()))
        }));
        libcc2rs::c_pthread_cond_timedwait(
            field_ptr!(this, cond_),
            {
                std_mutex::native_handle(LvalueRef::bind({
                    std_unique_lock_std_mutex_::mutex(LvalueRef::bind((lock).clone()))
                }))
            },
            end.as_pointer(),
        );
        return if {
            temporary!(__tmp_61: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            libcc2rs::is_lt({
                temporary!(__tmp_61 = Rc::new(RefCell::new({ std_chrono_steady_clock::now() })));
                operator_cmp_55(
                    LvalueRef::bind(__tmp_61.as_pointer()),
                    LvalueRef::bind((time).clone()),
                )
            })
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
            match { (code) as std_future_errc } {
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
pub fn future_category_83() -> LvalueRef<Const<std_error_category>> {
    let _ = category_84.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_84.with(|v| v.as_pointer()), __base));
}
pub fn make_error_code_85(mut e: std_future_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            e as i32,
            LvalueRef::bind(({ future_category_83() }).const_cast()),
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
            temporary!(__tmp_64: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_63: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_62: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_logic_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_62 = Rc::new(RefCell::new({
                        let mut __s =
                            (Ptr::<i8>::from_string_literal(b"std::future_error: ")).to_c_bytes();
                        __s.extend_from_slice(
                            &(*temporary!(__tmp_63, {
                                std_error_code::message(
                                    LvalueRef::bind(temporary!(
                                        __tmp_64 =
                                            Rc::new(RefCell::new({ make_error_code_85(e,) }))
                                    )),
                                    __tmp_63.as_pointer(),
                                )
                            })
                            .upgrade()
                            .deref()),
                        );
                        __s
                    }))
                )),
            )
        };
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write({ make_error_code_85(e) });
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_future_error>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write(field!(_a0, code_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_future_error>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
pub type std_future_status = i32;
pub const std_future_status_ready: std_future_status = 0;
pub const std_future_status_timeout: std_future_status = 1;
pub const std_future_status_deferred: std_future_status = 2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_future_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_int_,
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
            temporary!(__tmp_65: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_int_::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_65,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                        __tmp_65.as_pointer(),
                        RvalueRef::bind((state).clone())
                    )
                )),
            )
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_future_int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_int_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        {
            std___cpp2rust_future_int_::state(LvalueRef::bind(field_ptr!(this, __base)))
        };
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(RvalueRef::bind(
                field_ptr!(field_ptr!(this, __base), state_)
            ))
        );
        return ({
            std___cpp2rust_future_state_int_::get(LvalueRef::bind({
                std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(LvalueRef::bind(
                    state.as_pointer(),
                ))
            }))
        })
        .as_pointer()
        .read();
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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_shared_future_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_int_,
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
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_shared_future_int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_int_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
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
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_promise_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_promise_int_,
}
impl std_promise_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_promise_int_::constructor_1(field_ptr!(this, __base));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std_promise_int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_promise_int_::constructor_2(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn set_value_8(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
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
        };
        {
            std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                {
                    std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                        LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
                    )
                },
                __base
            )))
        };
    }
}
#[derive(TypeTraits, CppRecord)]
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
        std_condition_variable::constructor_1(field_ptr!(this, cond_));
        field!(this, exception_).write(ExceptionPtr::default());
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
        {
            std___cpp2rust_future_base::complete_virtual(LvalueRef::bind(this.clone()))
        };
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        'loop_: while !(field!(this, ready_).read()) {
            {
                std_condition_variable::wait(
                    LvalueRef::bind(field_ptr!(this, cond_)),
                    LvalueRef::bind(lock.as_pointer()),
                )
            };
        }
    }
    pub fn claim(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if field!(this, claimed_).read() {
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
    pub fn check_unclaimed(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if field!(this, claimed_).read() {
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
        {
            std_condition_variable::notify_all(LvalueRef::bind(field_ptr!(this, cond_)))
        };
    }
    pub fn set_exception(this: LvalueRef<Self>, exception: ExceptionPtr) {
        let this = this.as_pointer();
        let exception: Value<ExceptionPtr> = Rc::new(RefCell::new(exception));
        {
            std___cpp2rust_future_base::claim(LvalueRef::bind(this.clone()))
        };
        {
            field!(this, exception_).write({ ::std::mem::take(&mut (*exception.borrow_mut())) });
        };
    }
    pub fn abandon(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            object!(
                lock,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
            );
            if field!(this, claimed_).read() {
                return;
            }
            field!(this, claimed_).write(true);
        }
        {
            temporary!(__tmp_67: Value<std_future_error > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_66: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (temporary!(
                __tmp_66 = Rc::new(RefCell::new({
                    temporary!(
                        __tmp_67,
                        std_future_error::constructor_1(
                            __tmp_67.as_pointer(),
                            std_future_errc_broken_promise
                        )
                    );
                    make_exception_ptr_86(ParameterObject::bind(__tmp_67.as_pointer()))
                }))
            ))
            .with_mut(|__b0| {
                field!(this, exception_).write(::std::mem::take(__b0));
            })
        };
        {
            std___cpp2rust_future_base::finish(LvalueRef::bind(this.clone()))
        };
    }
    pub fn retrieve(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if field!(this, retrieved_).read() {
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
            temporary!(__tmp_68: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !(((*this.upgrade().deref()).exception_)
                == (*temporary!(__tmp_68 = Rc::new(RefCell::new(ExceptionPtr::default())))
                    .upgrade()
                    .deref()))
        } {
            libcc2rs::rethrow_exception(field!(this, exception_).cloned());
        }
    }
    pub fn wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_future_status {
        let this = this.as_pointer();
        let time = time.const_cast();
        if { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind(this.clone())) } {
            return std_future_status_deferred;
        }
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        'loop_: while !(field!(this, ready_).read()) {
            if {
                temporary!(__tmp_69: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                        temporary!(
                            __tmp_69 = Rc::new(RefCell::new({
                                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((time ).clone()) , )
                            }))
                        ),
                    ))
                }) <= 0_i64
            } {
                {
                    std_unique_lock_std_mutex_::unlock(LvalueRef::bind(lock.as_pointer()))
                };
                {
                    libcc2rs::yield_turn();
                    0
                };
                return std_future_status_timeout;
            }
            if (({
                std_condition_variable::wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(field_ptr!(this , cond_) ) , LvalueRef ::bind ( lock .as_pointer() ) , LvalueRef ::bind ( (time ).clone() ) , )
            }) == std_cv_status_timeout)
                && (!(field!(this, ready_).read()))
            {
                return std_future_status_timeout;
            }
        }
        return std_future_status_ready;
    }
}
impl Destructible for std___cpp2rust_future_base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cond_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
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
        {
            std___cpp2rust_future_base::wait(LvalueRef::bind(field_ptr!(this, __base)))
        };
        {
            std___cpp2rust_future_base::rethrow(LvalueRef::bind(field_ptr!(this, __base)))
        };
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
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_int_::__VTABLE_0));
        std_unique_ptr_int__std_default_delete_int__::construct(field_ptr!(this, value_));
    }
    pub fn set_1_int(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std___cpp2rust_future_base::claim(LvalueRef::bind(field_ptr!(this, __base)))
        };
        match ::libcc2rs::catch::<()>(&["..."], || {
            {
                std_unique_ptr_int__std_default_delete_int__::reset(
                    LvalueRef::bind(field_ptr!(this, value_)),
                    Ptr::alloc(value.read()),
                )
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                {
                    std___cpp2rust_future_base::unclaim(LvalueRef::bind(field_ptr!(this, __base)))
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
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
    }
    fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.const_cast();
        if {
            operator_eq_70(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        } {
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
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_future_int_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
    }
    pub fn wait_for_3_long_struct_std_ratio_1_(
        this: LvalueRef<Const<Self>>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) -> std_future_status {
        let this = this.const_cast();
        let time = time.const_cast();
        if {
            temporary!(__tmp_70: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            libcc2rs::is_lteq({
                temporary!(
                    __tmp_70 = Rc::new(RefCell::new({
                        std_chrono_duration_long__std_ratio_1__1__::zero()
                    }))
                );
                operator_cmp_49(
                    LvalueRef::bind((time).clone()),
                    LvalueRef::bind(__tmp_70.as_pointer()),
                )
            })
        } {
            return {
                temporary!(__tmp_71: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __object = field_ptr!(
                        ({ std___cpp2rust_future_int_::state(LvalueRef::bind(this.clone()),) })
                            .as_pointer(),
                        __base
                    );
                    temporary!(__tmp_71, std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_1(__tmp_71.as_pointer()) );
                    std___cpp2rust_future_base::wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_71.as_pointer() ) , )
                }
            };
        }
        return {
            temporary!(__tmp_72: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(
                    ({ std___cpp2rust_future_int_::state(LvalueRef::bind(this.clone()),) })
                        .as_pointer(),
                    __base
                );
                temporary!(
                    __tmp_72 = Rc::new(RefCell::new({
                        __cpp2rust_deadline_73(LvalueRef::bind((time).clone()))
                    }))
                );
                std___cpp2rust_future_base::wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_72.as_pointer() ) , )
            }
        };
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
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_promise_int_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_promise_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        {
            make_shared_69(field_ptr!(this, state_))
        };
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_promise_int_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
    }
    pub fn get_future(this: LvalueRef<Self>, __return: Ptr<std_future_int_>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_future_base::retrieve(LvalueRef::bind(field_ptr!(
                ({ std___cpp2rust_promise_int_::state(LvalueRef::bind(this.clone()),) })
                    .as_pointer(),
                __base
            )))
        };
        {
            temporary!(__tmp_73: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_future_int_::constructor_2(
                __return.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_73,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                        __tmp_73.as_pointer(),
                        LvalueRef::bind(field_ptr!(this, state_))
                    )
                )),
            )
        };
        return;
    }
    fn state(this: LvalueRef<Self>) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.as_pointer();
        if {
            operator_eq_70(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        } {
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
        let this = this.as_pointer();
        if !({
            operator_eq_70(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            {
                std___cpp2rust_future_base::abandon(LvalueRef::bind(field_ptr!(
                    {
                        std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, state_)),
                        )
                    },
                    __base
                )))
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
    }
}
libcc2rs::shared_static!(
    static category_84: Value<std___cpp2rust_future_category> = {
        let __static: Value<std___cpp2rust_future_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_future_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_future_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_84.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub c: i8,
    #[offset(2)]
    pub s: i16,
}
impl S {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<S>>) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({ field!(this, c).read() as i32 } == { field!(_a0, c).read() as i32 })
            && ({ field!(this, s).read() as i32 } == { field!(_a0, s).read() as i32 });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%d%d%d\n", false as i32, true as i32, true as i32);
    object!(
        a,
        std_atomic_S_::constructor_2(S {
            c: ('a' as i8),
            s: 1_i16,
        })
    );
    let old: Value<S> = Rc::new(RefCell::new({
        std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::load(
            LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),
            memory_order_seq_cst_0.with(|rc| *rc.borrow()),
        )
    }));
    'loop_: while !({
        std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::compare_exchange_weak_10(
            LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),
            LvalueRef::bind(old.as_pointer()),
            S {
                c: ((({ (*old.borrow()).c } as i32) + 1) as i8),
                s: ((({ (*old.borrow()).s } as i32) + 1) as i16),
            },
            memory_order_seq_cst_0.with(|rc| *rc.borrow()),
        )
    }) {}
    printf!(
        b"%c %d\n",
        {
            ({
                std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::load(
                    LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                )
            })
            .c
        } as i32,
        {
            ({
                std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::load(
                    LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                )
            })
            .s
        } as i32
    );
    let wrong: Value<S> = Rc::new(RefCell::new(S {
        c: ('z' as i8),
        s: 1_i16,
    }));
    printf!(
        b"%d",
        ({
            std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::compare_exchange_strong_8 ( LvalueRef::bind(field_ptr!(a .as_pointer() , __base) ) , LvalueRef ::bind ( wrong .as_pointer() ) , <S >::default() , memory_order_seq_cst_0 .with(|rc| *rc.borrow()) , )
        }) as i32
    );
    printf!(b" %c\n", { (*wrong.borrow()).c } as i32);
    object!(
        top,
        std_atomic_S_::constructor_2(S {
            c: ('t' as i8),
            s: 0_i16,
        })
    );
    object!(mut threads, CxxVector<std_thread>, |threads| {
        CxxVector::construct(threads, ())
    });
    {
        let mut i: i32 = 0;
        'loop_: while i < 4 {
            'for_body: {
                CxxVector::emplace_back( &mut threads  , (<RvalueRef<FnPtr<fn()> >>::bind((Rc::new(RefCell::new(lambda! ( { let top : Ptr< std_atomic_S_ > = top .as_pointer() ;
} , | | { { let mut j : i32 = 0 ;
;
;
'loop_: while   j < 100   { 'for_body: { let p : Value<S > = Rc::new(RefCell::new(  { std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::load ( LvalueRef::bind(field_ptr!(top , __base) ) , memory_order_seq_cst_0 .with(|rc| *rc.borrow()) , ) }   )) ;
;
;
'loop_: while ! (   { std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::compare_exchange_weak_10 ( LvalueRef::bind(field_ptr!(top , __base) ) , LvalueRef ::bind ( p .as_pointer() ) , S { c : { (*p.borrow()) . c  } , s : ( (   ( { (*p.borrow()) . s  } as i32 ) + 1   ) as i16 ) , } , memory_order_seq_cst_0 .with(|rc| *rc.borrow()) , ) }   ) { } } j . postfix_inc () ;
} } } ) ))).as_pointer() ),)) ;
            }
            i.postfix_inc();
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<std_thread>> =
            Rc::new(RefCell::new((threads).begin()));
        let __end1: Value<RandomAccessIterator<std_thread>> =
            Rc::new(RefCell::new((threads).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let t: Ptr<std_thread> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                std_thread::join(LvalueRef::bind((t).clone()))
            };
        }
    }
    printf!(b"%d\n", {
        ({
            std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::load(
                LvalueRef::bind(field_ptr!(top.as_pointer(), __base)),
                memory_order_seq_cst_0.with(|rc| *rc.borrow()),
            )
        })
        .s
    } as i32);
    let object: Value<S> = Rc::new(RefCell::new(S {
        c: ('q' as i8),
        s: 5_i16,
    }));
    object!(
        ref_,
        std_atomic_ref_S_::constructor_1(LvalueRef::bind(object.as_pointer()))
    );
    let expected: Value<S> = Rc::new(RefCell::new(*object.borrow()));
    printf!(
        b"%d %d\n",
        ({
            std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__::compare_exchange_strong_8 ( LvalueRef::bind(field_ptr!(ref_ .as_pointer() , __base) ) , LvalueRef ::bind ( expected .as_pointer() ) , S { c : ( 'r' as i8 ) , s : 6_i16 , } , memory_order_seq_cst_0 .with(|rc| *rc.borrow()) , )
        }) as i32,
        { (*object.borrow()).s } as i32
    );
    object!(p, std_promise_int_::constructor_1());
    object!(f, std_future_int_, |f| ({
        std___cpp2rust_promise_int_::get_future(
            LvalueRef::bind(field_ptr!(p.as_pointer(), __base)),
            f.clone(),
        )
    }));
    {
        temporary!(__tmp_75: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (({
                let __object = field_ptr!(f.as_pointer(), __base);
                temporary!(
                    __tmp_74,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_3_2(
                        __tmp_74.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_75 = Rc::new(RefCell::new(0))))
                    )
                );
                std___cpp2rust_future_int_::wait_for_3_long_struct_std_ratio_1_(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_74.as_pointer()),
                )
            }) == std_future_status_timeout) as i32
        )
    };
    object!(setter, std_thread, |setter| {
        temporary!(__tmp_76: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_thread::constructor_2_2(
            setter.clone(),
            RvalueRef::bind(temporary!(
                __tmp_76 = Rc::new(RefCell::new(lambda!(
                    {
                        let p: Ptr<std_promise_int_> = p.as_pointer();
                    },
                    || {
                        {
                            temporary!(__tmp_77: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                temporary!(__tmp_77 = Rc::new(RefCell::new(3)));
                                std_promise_int_::set_value_8(
                                    LvalueRef::bind((p).clone()),
                                    RvalueRef::bind(__tmp_77.as_pointer()),
                                )
                            }
                        };
                    }
                )))
            )),
        )
    });
    'loop_: while {
        temporary!(__tmp_79: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_78: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            let __object = field_ptr!(f.as_pointer(), __base);
            temporary!(
                __tmp_78,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_2(
                    __tmp_78.as_pointer(),
                    LvalueRef::bind(temporary!(__tmp_79 = Rc::new(RefCell::new(0))))
                )
            );
            std___cpp2rust_future_int_::wait_for_3_long_struct_std_ratio_1_(
                LvalueRef::bind(__object),
                LvalueRef::bind(__tmp_78.as_pointer()),
            )
        }) != std_future_status_ready
    } {}
    printf!(b"%d\n", {
        std_future_int_::get(LvalueRef::bind(f.as_pointer()))
    });
    {
        std_thread::join(LvalueRef::bind(setter.as_pointer()))
    };
    0
}
pub fn make_exception_ptr_86(object: ParameterObject<std_future_error>) -> ExceptionPtr {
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
            std_thread::constructor_2_1(__p.clone(), RvalueRef::bind((args).clone()));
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
impl Constructor<(RvalueRef<Self>,)> for std_thread {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_thread::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_std___cpp2rust_future_state_int__ {}
libcc2rs::foreign_struct!(std_is_array_std___cpp2rust_future_state_int__);
libcc2rs::foreign_struct!(__pthread_cond_s);
libcc2rs::foreign_struct!(__atomic_wide_counter);
libcc2rs::foreign_struct!(anon_60);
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
impl MoveAssignable for std_future_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_future_int_::move_assign is never defined")
    }
}
impl MoveAssignable for std_promise_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_promise_int_::move_assign is never defined")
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
    let _ = memory_order_seq_cst_0.with(|_| ());
    let _ = __refers_4.with(|_| ());
    let _ = __refers_5.with(|_| ());
    let _ = num_7.with(|_| ());
    let _ = den_9.with(|_| ());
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
    let _ = __is_ratio_v_21.with(|_| ());
    let _ = __is_ratio_v_22.with(|_| ());
    let _ = __is_ratio_v_23.with(|_| ());
    let _ = __is_ratio_v_24.with(|_| ());
    let _ = __is_ratio_v_25.with(|_| ());
    let _ = __is_ratio_v_26.with(|_| ());
    let _ = __is_ratio_v_27.with(|_| ());
    let _ = __is_ratio_v_28.with(|_| ());
    let _ = __is_ratio_v_29.with(|_| ());
    let _ = __is_ratio_v_30.with(|_| ());
    let _ = __is_ratio_v_31.with(|_| ());
    let _ = __is_ratio_v_32.with(|_| ());
    let _ = __is_ratio_v_33.with(|_| ());
    let _ = ratio_less_v_34.with(|_| ());
    let _ = ratio_less_v_36.with(|_| ());
    let _ = treat_as_floating_point_v_43.with(|_| ());
    let _ = treat_as_floating_point_v_44.with(|_| ());
    let _ = is_steady_57.with(|_| ());
    let _ = is_steady_58.with(|_| ());
    let _ = in_place_index_59.with(|_| ());
    let _ = __has_operator_74.with(|_| ());
    let _ = __has_operator_76.with(|_| ());
    let _ = __has_operator_78.with(|_| ());
}
