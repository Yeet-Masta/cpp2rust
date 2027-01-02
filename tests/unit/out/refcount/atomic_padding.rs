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
    pub static num_21: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
libcc2rs::shared_static!(
    pub static den_22: Value<i64> = Rc::new(RefCell::new((86400 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__86400_ {}
libcc2rs::shared_static!(
    pub static num_24: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
libcc2rs::shared_static!(
    pub static den_25: Value<i64> = Rc::new(RefCell::new((60 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__60_ {}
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
        field!(this, count_).write({ temporary!(__tmp_2: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(  { duration_cast_27 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
        field!(this, count_).write({ temporary!(__tmp_4: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { duration_cast_28 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_5: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(  { duration_cast_29 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_6: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(  { duration_cast_30 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
        field!(this, count_).write({ temporary!(__tmp_10: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(temporary!(__tmp_10 = Rc::new(RefCell::new(  { duration_cast_31 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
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
pub struct std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, since_epoch_).write(  { std_chrono_duration_long__std_ratio_1__1000000000__::zero ( ) }   ); } pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return field!(this , since_epoch_).read() ;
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
            temporary!(__tmp_12: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(  { std_chrono_duration_long__std_ratio_1__1__::min ( ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn max()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_13: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(  { std_chrono_duration_long__std_ratio_1__1__::max ( ) }   ))) )) ;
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
pub fn duration_cast_32(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_14: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_14 = Rc::new(RefCell::new(if (1000000000 as i64) == 1_i64 {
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
pub fn duration_cast_27(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_15: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_15 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_31(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_16: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_16 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_28(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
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
                    __tmp_17 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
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
pub fn duration_cast_29(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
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
pub fn duration_cast_33(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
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
pub fn duration_cast_34(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_20: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_20 = Rc::new(RefCell::new(if (86400 as i64) == 1_i64 {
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
pub fn duration_cast_35(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_21: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_21 = Rc::new(RefCell::new(if (60 as i64) == 1_i64 {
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
pub fn duration_cast_30(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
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
impl std_chrono_duration_long__std_ratio_31556952__1__ {}
impl std_chrono_duration_long__std_ratio_31556952__1__ {}
impl std_chrono_duration_long__std_ratio_2629746__1__ {}
impl std_chrono_duration_long__std_ratio_2629746__1__ {}
pub fn operator_add_36(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_24: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_23 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_24 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_25 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_add_37(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_27: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_26 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_27 = Rc::new(RefCell::new(a.read()))),
                                ))
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_28 = Rc::new(RefCell::new(b.read()))),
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
pub fn operator_add_38(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_30: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_29 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_30 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_31 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_sub_39(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_33: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_32 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_33 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_34 = Rc::new(RefCell::new(b.read()))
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
pub fn operator_sub_40(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_36: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_35 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_36 = Rc::new(RefCell::new(a.read()))),
                                ))
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    temporary!(__tmp_37 = Rc::new(RefCell::new(b.read()))),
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
pub fn operator_sub_41(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_39: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_38 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_39 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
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
pub fn operator_eq_42(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_41: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            {
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_41 = Rc::new(RefCell::new(a.read()))
                )))
            }
        } == {
            {
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_42 = Rc::new(RefCell::new(b.read()))
                )))
            }
        })
    };
}
pub fn operator_cmp_43(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_43: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_43 = Rc::new(RefCell::new(a.read()))
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_44 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_44(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_45: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_45 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_46 = Rc::new(RefCell::new(b.read()))),
                ))
            }),
        ))
    };
}
pub fn operator_cmp_45(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_47: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_47,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                        __tmp_47.as_pointer(),
                        LvalueRef::bind((a).clone())
                    )
                )))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_48 = Rc::new(RefCell::new(b.read()))
                )))
            }),
        ))
    };
}
pub fn operator_cmp_46(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_49: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_49 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(
                        __tmp_50,
                        std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(
                            __tmp_50.as_pointer(),
                            LvalueRef::bind((b).clone())
                        )
                    ),
                ))
            }),
        ))
    };
}
pub fn operator_cmp_47(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_51: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(
                        __tmp_51,
                        std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(
                            __tmp_51.as_pointer(),
                            LvalueRef::bind((a).clone())
                        )
                    ),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_52 = Rc::new(RefCell::new(b.read()))),
                ))
            }),
        ))
    };
}
pub fn ceil_48(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        duration_cast_27(LvalueRef::bind((d).clone()))
    }));
    if libcc2rs::is_lt({
        operator_cmp_46(
            LvalueRef::bind(t.as_pointer()),
            LvalueRef::bind((d).clone()),
        )
    }) {
        return {
            temporary!(__tmp_53: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_53 = Rc::new(RefCell::new(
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
}
pub fn floor_49(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_86400__1__> = Rc::new(RefCell::new({
        duration_cast_34(LvalueRef::bind((d).clone()))
    }));
    if libcc2rs::is_gt({
        operator_cmp_45(
            LvalueRef::bind(t.as_pointer()),
            LvalueRef::bind((d).clone()),
        )
    }) {
        return {
            temporary!(__tmp_54: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_54 = Rc::new(RefCell::new(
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
pub fn floor_50(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t = t.const_cast();
    return {
        temporary!(__tmp_56: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(  { temporary!(__tmp_56 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); floor_49 ( LvalueRef ::bind ( __tmp_56.as_pointer() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_51(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_58: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_57 = Rc::new(RefCell::new(  { temporary!(__tmp_58 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_add_36 ( LvalueRef ::bind ( __tmp_58.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_52(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ {
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_60: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_59 = Rc::new(RefCell::new(  { temporary!(__tmp_60 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_add_37 ( LvalueRef ::bind ( __tmp_60.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}pub fn operator_add_53 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_62: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(  { temporary!(__tmp_62 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_add_38 ( LvalueRef ::bind ( __tmp_62.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_54(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_64: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_63 = Rc::new(RefCell::new(  { temporary!(__tmp_64 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_sub_39 ( LvalueRef ::bind ( __tmp_64.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_55(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ {
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_66: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_65 = Rc::new(RefCell::new(  { temporary!(__tmp_66 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_sub_40 ( LvalueRef ::bind ( __tmp_66.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_56(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_67: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_68: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_67 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_68 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_sub_39(
                LvalueRef::bind(__tmp_67.as_pointer()),
                LvalueRef::bind(__tmp_68.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_57(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_69: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_70: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_69 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_70 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_sub_41(
                LvalueRef::bind(__tmp_69.as_pointer()),
                LvalueRef::bind(__tmp_70.as_pointer()),
            )
        }
    };
}
pub fn operator_eq_58(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_71: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_71 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_72 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_eq_42(
                LvalueRef::bind(__tmp_71.as_pointer()),
                LvalueRef::bind(__tmp_72.as_pointer()),
            )
        }
    };
}
pub fn operator_cmp_59(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_73: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_73 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_74 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_cmp_43(
                LvalueRef::bind(__tmp_73.as_pointer()),
                LvalueRef::bind(__tmp_74.as_pointer()),
            )
        }
    };
}
pub fn operator_cmp_60(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_75: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_75 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_76 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_cmp_47(
                LvalueRef::bind(__tmp_75.as_pointer()),
                LvalueRef::bind(__tmp_76.as_pointer()),
            )
        }
    };
}
pub fn operator_cmp_61(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_77: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_78: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_77 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_78 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_cmp_44(
                LvalueRef::bind(__tmp_77.as_pointer()),
                LvalueRef::bind(__tmp_78.as_pointer()),
            )
        }
    };
}
pub fn __read_clock_62(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let time: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_79 = { time.as_pointer() };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw(id)) {
            Ok(__ts) => {
                (__tmp_79).with_mut(|__t| {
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
        temporary!(__tmp_80: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_80 = Rc::new(RefCell::new(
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
    pub static is_steady_63: Value<bool> = Rc::new(RefCell::new(false));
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
            temporary!(__tmp_81: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_81 = Rc::new(RefCell::new(  { __read_clock_62 ( libc::CLOCK_REALTIME , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t = t.const_cast();
        return {
            temporary!(__tmp_83: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_82: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_82 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_83 = Rc::new(RefCell::new({
                                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , )
                            }))
                        );
                        duration_cast_32(LvalueRef::bind(__tmp_83.as_pointer()))
                    }))
                )))
            }) as ::libc::time_t
        };
    }    pub fn from_time_t ( t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let t: Value<::libc::time_t> = Rc::new(RefCell::new(t));
        return {
            temporary!(__tmp_85: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_84: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_84, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_84.as_pointer(), LvalueRef::bind(temporary!(__tmp_85, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_85.as_pointer(), LvalueRef::bind((t .as_pointer() ).reinterpret_cast::<i64 >() )) ) )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
libcc2rs::shared_static!(
    pub static is_steady_64: Value<bool> = Rc::new(RefCell::new(true));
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
            temporary!(__tmp_86: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_86 = Rc::new(RefCell::new(  { __read_clock_62 ( libc::CLOCK_MONOTONIC , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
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
pub struct anon_65 {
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
    pub fn __value32(this: Ptr<Self>) -> Ptr<anon_65> {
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
libcc2rs::shared_static!(
    pub static npos_66: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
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
                        char_traits_lt_67(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_67(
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
                    char_traits_eq_68(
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
            temporary!(__tmp_87: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_87 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_68(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_87.as_pointer()),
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
pub fn operator_eq_69(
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
pub fn operator_eq_70(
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
pub fn operator_cmp_71(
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
pub fn __invoke_72(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call()
        };
        return;
    }
}
pub fn __invoke_73(f: RvalueRef<FnPtr<fn()>>) {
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
                LvalueRef::bind(({ generic_category_75() }).const_cast()),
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
                category_: (({ generic_category_75() }).const_cast()),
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
                LvalueRef::bind(({ system_category_76() }).const_cast()),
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
                category_: (({ system_category_76() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_77(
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
            temporary!(__tmp_88: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_88 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_77(
                    LvalueRef::bind(__tmp_88.as_pointer()),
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
                    LvalueRef::bind(({ generic_category_75() }).const_cast()),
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
pub fn generic_category_75() -> LvalueRef<Const<std_error_category>> {
    let _ = category_78.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_78.with(|v| v.as_pointer()), __base));
}
pub fn system_category_76() -> LvalueRef<Const<std_error_category>> {
    let _ = category_79.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_79.with(|v| v.as_pointer()), __base));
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
            temporary!(__tmp_89: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_89, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_89.as_pointer(),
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
            temporary!(__tmp_91: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_90: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_90 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_91, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_91.as_pointer(),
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
            temporary!(__tmp_92: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_92 = Rc::new(RefCell::new({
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
            temporary!(__tmp_93: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_93 = Rc::new(RefCell::new({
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
    static category_78: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_78.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static category_79: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_79.with(Value::clone).as_pointer(),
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
            temporary!(__tmp_94: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_94,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                            __tmp_94.as_pointer(),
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
            temporary!(__tmp_95: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_95,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                            __tmp_95.as_pointer(),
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
pub fn make_shared_80(__return: Ptr<std_shared_ptr_std___cpp2rust_future_state_int__>) {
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
pub fn operator_eq_81(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_future_state_int__::to_bool(LvalueRef::bind((p).clone()))
    });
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
    pub static last_82: Value<std_chrono_last_spec> =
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
            temporary!(__tmp_97: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_96: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_96,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_96.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_97 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_96.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_99: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_98: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_98,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_98.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_99 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_98.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_pointer();
        let mut old: std_chrono_day = *this.upgrade().deref();
        {
            temporary!(__tmp_101: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_100: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_100,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_100.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_101 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_100.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_pointer();
        let mut old: std_chrono_day = *this.upgrade().deref();
        {
            temporary!(__tmp_103: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_102: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_102,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_102.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_103 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_102.as_pointer()),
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
            temporary!(__tmp_105: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_104: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_104,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_104.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_105 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_104.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_107: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_106: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_106,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_106.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_107 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_106.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_pointer();
        let mut old: std_chrono_month = *this.upgrade().deref();
        {
            temporary!(__tmp_109: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_108: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_108,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_108.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_109 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_108.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_pointer();
        let mut old: std_chrono_month = *this.upgrade().deref();
        {
            temporary!(__tmp_111: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_110: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_110,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        __tmp_110.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_111 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_110.as_pointer()),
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
            temporary!(__tmp_113: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_112: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_112,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_112.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_113 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_112.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_11(this: LvalueRef<Self>) -> LvalueRef<std_chrono_year> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_115: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_114: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_114,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_114.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_115 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_114.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_pointer();
        let mut old: std_chrono_year = *this.upgrade().deref();
        {
            temporary!(__tmp_117: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_116: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_116,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_116.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_117 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_116.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_13(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_pointer();
        let mut old: std_chrono_year = *this.upgrade().deref();
        {
            temporary!(__tmp_119: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_118: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_118,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        __tmp_118.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_119 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_118.as_pointer()),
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
pub fn operator_add_83(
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
        field!(this, value_).write({ temporary!(__tmp_120: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_weekday::__of (   { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_120 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) }   )))) , ) }   , ) }   } );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        field!(this, value_).write({ temporary!(__tmp_121: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_weekday::__of (   { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_121 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) }   )))) , ) }   , ) }   } );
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
            temporary!(__tmp_123: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_122: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_122,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_122.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_123 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_122.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec_10(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_125: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_124: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_124,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_124.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_125 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_124.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_post_inc_11(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_pointer();
        let mut old: std_chrono_weekday = *this.upgrade().deref();
        {
            temporary!(__tmp_127: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_126: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_126,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_126.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_127 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_126.as_pointer()),
                )
            }
        };
        return old;
    }
    pub fn operator_post_dec_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_pointer();
        let mut old: std_chrono_weekday = *this.upgrade().deref();
        {
            temporary!(__tmp_129: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_128: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_128,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_128.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_129 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_128.as_pointer()),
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
            temporary!(__tmp_131: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_130: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_130,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                        __tmp_130.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_131 = Rc::new(RefCell::new(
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
                    LvalueRef::bind(__tmp_130.as_pointer()),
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
pub fn operator_sub_84(
    a: LvalueRef<Const<std_chrono_weekday>>,
    b: LvalueRef<Const<std_chrono_weekday>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_132: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_3(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_132 = Rc::new(RefCell::new(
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
pub fn operator_add_85(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    let mut m: i64 = {
        temporary!(__tmp_133: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            (({
                std_chrono_month::to_u32(LvalueRef::bind(temporary!(
                    __tmp_133 = Rc::new(RefCell::new({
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
        temporary!(__tmp_135: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_134: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_136: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_134,
                    std_chrono_year::constructor_2(
                        __tmp_134.as_pointer(),
                        ({
                            ({
                                std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                                    __tmp_135 = Rc::new(RefCell::new({
                                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                                    }))
                                )))
                            }) as i64
                        } + { y }) as i32
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_136,
                    std_chrono_month::constructor_2(
                        __tmp_136.as_pointer(),
                        ((m - (y * 12_i64)) + 1_i64) as u32
                    )
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_86(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_138: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_137: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_139: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_137 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_138 = Rc::new(RefCell::new({
                                std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                            }))
                        );
                        operator_add_83(
                            LvalueRef::bind(__tmp_138.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_139 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_87(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_141: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_140: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_140,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_140.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_141 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_85(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_140.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_88(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_143: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_142: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_142,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_142.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_143 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_86(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_142.as_pointer()),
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
            operator_add_85(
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
            operator_sub_87(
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
            operator_add_86(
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
            operator_sub_88(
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
        this.write ( { temporary!(__tmp_144: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::__of (   { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_144 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) }   )))) , ) }   , ) }   } ) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date = date.const_cast();
        this.write ( { temporary!(__tmp_145: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::__of (   { std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(temporary!(__tmp_145 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind((date ).clone()) , ) }   )))) , ) }   , ) }   } ) ;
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
            temporary!(__tmp_147: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_146: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_146, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(__tmp_146.as_pointer(), LvalueRef::bind(temporary!(__tmp_147 = Rc::new(RefCell::new(  ( ( era * 146097_i64 ) + n ) - 719468_i64   ))) )) ) )) ;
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
            temporary!(__tmp_149: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_148: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_148 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_149 = Rc::new(RefCell::new(  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind((this ).clone()) , ) }   )))) , ) }   ))) )) ;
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
            temporary!(__tmp_150: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_151: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_152: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_year_month_day> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_year_month_day::constructor_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_150,
                        std_chrono_year::constructor_2(
                            __tmp_150.as_pointer(),
                            ((y + (era * 400_i64)) + ((if m >= 10_i64 { 1 } else { 0 }) as i64))
                                as i32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_151,
                        std_chrono_month::constructor_2(
                            __tmp_151.as_pointer(),
                            if m < 10_i64 { m + 3_i64 } else { m - 9_i64 } as u32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_152,
                        std_chrono_day::constructor_2(__tmp_152.as_pointer(), d as u32)
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
pub fn operator_add_89(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_154: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_155: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_153: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_153,
                std_chrono_year_month::constructor_2(
                    __tmp_153.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_154 = Rc::new(RefCell::new({
                            std_chrono_year_month_day::year(LvalueRef::bind((a).clone()))
                        }))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_155 = Rc::new(RefCell::new({
                            std_chrono_year_month_day::month(LvalueRef::bind((a).clone()))
                        }))
                    ))
                )
            );
            operator_add_85(
                LvalueRef::bind(__tmp_153.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        }
    }));
    return {
        temporary!(__tmp_156: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_157: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_158: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_156 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_157 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_158 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::day(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_90(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_160: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_159: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_161: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_162: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_159 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_160 = Rc::new(RefCell::new({
                                std_chrono_year_month_day::year(LvalueRef::bind((a).clone()))
                            }))
                        );
                        operator_add_83(
                            LvalueRef::bind(__tmp_160.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_161 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_162 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::day(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_91(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_164: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_163: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_163,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_163.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_164 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_89(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_163.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_92(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_166: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_165: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_165,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_165.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_166 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_90(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_165.as_pointer()),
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
            operator_add_89(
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
            operator_sub_91(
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
            operator_add_90(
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
            operator_sub_92(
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
            temporary!(__tmp_167: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_day> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_day::constructor_2(__v.as_pointer(), {
                    temporary!(
                        __tmp_167 = Rc::new(RefCell::new({
                            std_chrono_month_day_last::month(LvalueRef::bind(field_ptr!(
                                this, last_
                            )))
                        }))
                    );
                    std_chrono_year_month_day::__last(
                        LvalueRef::bind(field_ptr!(this, year_)),
                        LvalueRef::bind(__tmp_167.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }    pub fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.const_cast();
        return {
            temporary!(__tmp_169: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_170: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_168: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_168, std_chrono_year_month_day::constructor_2(__tmp_168.as_pointer(), LvalueRef::bind(field_ptr!(this , year_) ), LvalueRef::bind(temporary!(__tmp_169 = Rc::new(RefCell::new(  { std_chrono_month_day_last::month ( LvalueRef::bind(field_ptr!(this , last_) ) , ) }   ))) ), LvalueRef::bind(temporary!(__tmp_170 = Rc::new(RefCell::new(  { std_chrono_year_month_day_last::day ( LvalueRef::bind(this.clone()) , ) }   ))) )) )) , )
            }
        };
    }
    pub fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____11(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.const_cast();
        return {
            temporary!(__tmp_172: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_171: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_171 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_172 = Rc::new(RefCell::new(  { std_chrono_year_month_day_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind((this ).clone()) , ) }   )))) , ) }   ))) )) ;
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
            temporary!(__tmp_173: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_174: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chrono_year_month_weekday::constructor_5(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_173,
                    std_chrono_year_month_day::constructor_3(
                        __tmp_173.as_pointer(),
                        LvalueRef::bind((date).clone())
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_174,
                    std_chrono_weekday::constructor_3(
                        __tmp_174.as_pointer(),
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
            temporary!(__tmp_175: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_176: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chrono_year_month_weekday::constructor_5(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_175,
                    std_chrono_year_month_day::constructor_4(
                        __tmp_175.as_pointer(),
                        LvalueRef::bind((date).clone())
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_176,
                    std_chrono_weekday::constructor_4(
                        __tmp_176.as_pointer(),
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
        let first : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_178: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_177: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_177, std_chrono_year_month_day::constructor_2(__tmp_177.as_pointer(), LvalueRef::bind(field_ptr!(this , year_) ), LvalueRef::bind(field_ptr!(this , month_) ), LvalueRef::bind(temporary!(__tmp_178, std_chrono_day::constructor_2(__tmp_178.as_pointer(), 1_u32 ) ) )) )) , ) }   } )) ;
        return {
            temporary!(__tmp_181: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_182: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_180: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_179: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_184: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_183: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_179 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_180 = Rc::new(RefCell::new({
                                temporary!(
                                    __tmp_181 = Rc::new(RefCell::new({
                                        std_chrono_year_month_weekday::weekday(LvalueRef::bind(
                                            this.clone(),
                                        ))
                                    }))
                                );
                                temporary!(
                                    __tmp_182,
                                    std_chrono_weekday::constructor_3(
                                        __tmp_182.as_pointer(),
                                        LvalueRef::bind(first.as_pointer())
                                    )
                                );
                                operator_sub_84(
                                    LvalueRef::bind(__tmp_181.as_pointer()),
                                    LvalueRef::bind(__tmp_182.as_pointer()),
                                )
                            }))
                        );
                        operator_add_51(
                            LvalueRef::bind(first.as_pointer()),
                            LvalueRef::bind(__tmp_180.as_pointer()),
                        )
                    }))
                );
                temporary!(
                    __tmp_183,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_183.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_184 = Rc::new(RefCell::new(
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
                operator_add_51(
                    LvalueRef::bind(__tmp_179.as_pointer()),
                    LvalueRef::bind(__tmp_183.as_pointer()),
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
            temporary!(__tmp_186: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_185: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_185 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_186 = Rc::new(RefCell::new(  { std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind((this ).clone()) , ) }   )))) , ) }   ))) )) ;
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
            temporary!(__tmp_189: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_188: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_187: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({ std_chrono_year_month_weekday::index(LvalueRef::bind(this.clone())) }) < 5_u32)
                || ({
                    std_chrono_month::operator_eq(
                        LvalueRef::bind(temporary!(
                            __tmp_187 = Rc::new(RefCell::new({
                                std_chrono_year_month_day::month(LvalueRef::bind(temporary!(
                                    __tmp_188,
                                    std_chrono_year_month_day::constructor_3(
                                        __tmp_188.as_pointer(),
                                        LvalueRef::bind(temporary!(
                                            __tmp_189 = Rc::new(RefCell::new({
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
            temporary!(__tmp_190: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chrono_weekday_indexed::constructor_2(
                field_ptr!(this, weekday_),
                LvalueRef::bind((day).clone()),
                ((({
                    std_chrono_day::to_u32(LvalueRef::bind(temporary!(
                        __tmp_190 = Rc::new(RefCell::new({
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
        let last : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_192: Value<std_chrono_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_191: Value<std_chrono_year_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(temporary!(__tmp_191, std_chrono_year_month_day_last::constructor_1(__tmp_191.as_pointer(), LvalueRef::bind(field_ptr!(this , year_) ), LvalueRef::bind(temporary!(__tmp_192, std_chrono_month_day_last::constructor_1(__tmp_192.as_pointer(), LvalueRef::bind(field_ptr!(this , month_) )) ) )) )) , ) }   } )) ;
        return {
            temporary!(__tmp_194: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_195: Value<std_chrono_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_193: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_193 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_194,
                            std_chrono_weekday::constructor_3(
                                __tmp_194.as_pointer(),
                                LvalueRef::bind(last.as_pointer())
                            )
                        );
                        temporary!(
                            __tmp_195 = Rc::new(RefCell::new({
                                std_chrono_year_month_weekday_last::weekday(LvalueRef::bind(
                                    this.clone(),
                                ))
                            }))
                        );
                        operator_sub_84(
                            LvalueRef::bind(__tmp_194.as_pointer()),
                            LvalueRef::bind(__tmp_195.as_pointer()),
                        )
                    }))
                );
                operator_sub_54(
                    LvalueRef::bind(last.as_pointer()),
                    LvalueRef::bind(__tmp_193.as_pointer()),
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
            temporary!(__tmp_197: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_196: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_196 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_197 = Rc::new(RefCell::new(  { std_chrono_year_month_weekday_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind((this ).clone()) , ) }   )))) , ) }   ))) )) ;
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
pub fn operator_add_93(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_199: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_200: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_198: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_198,
                std_chrono_year_month::constructor_2(
                    __tmp_198.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_199 = Rc::new(RefCell::new({
                            std_chrono_year_month_day_last::year(LvalueRef::bind((a).clone()))
                        }))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_200 = Rc::new(RefCell::new({
                            std_chrono_year_month_day_last::month(LvalueRef::bind((a).clone()))
                        }))
                    ))
                )
            );
            operator_add_85(
                LvalueRef::bind(__tmp_198.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        }
    }));
    return {
        temporary!(__tmp_201: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_203: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_202: Value<std_chrono_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_201 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_202,
                    std_chrono_month_day_last::constructor_1(
                        __tmp_202.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_203 = Rc::new(RefCell::new({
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
pub fn operator_add_94(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_205: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_204: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_207: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_206: Value<std_chrono_month_day_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_204 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_205 = Rc::new(RefCell::new({
                                std_chrono_year_month_day_last::year(LvalueRef::bind((a).clone()))
                            }))
                        );
                        operator_add_83(
                            LvalueRef::bind(__tmp_205.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_206,
                    std_chrono_month_day_last::constructor_1(
                        __tmp_206.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_207 = Rc::new(RefCell::new({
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
pub fn operator_sub_95(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_209: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_208: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_208,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_208.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_209 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_93(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_208.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_96(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_211: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_210: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_210,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_210.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_211 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_94(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_210.as_pointer()),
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
            operator_add_93(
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
            operator_sub_95(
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
            operator_add_94(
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
            operator_sub_96(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_add_97(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_213: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_214: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_212: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_212,
                std_chrono_year_month::constructor_2(
                    __tmp_212.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_213 = Rc::new(RefCell::new({
                            std_chrono_year_month_weekday::year(LvalueRef::bind((a).clone()))
                        }))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_214 = Rc::new(RefCell::new({
                            std_chrono_year_month_weekday::month(LvalueRef::bind((a).clone()))
                        }))
                    ))
                )
            );
            operator_add_85(
                LvalueRef::bind(__tmp_212.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        }
    }));
    return {
        temporary!(__tmp_215: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_216: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_217: Value<std_chrono_weekday_indexed > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_215 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_216 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_217 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday::weekday_indexed(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_98(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_219: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_218: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_220: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_221: Value<std_chrono_weekday_indexed > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_218 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_219 = Rc::new(RefCell::new({
                                std_chrono_year_month_weekday::year(LvalueRef::bind((a).clone()))
                            }))
                        );
                        operator_add_83(
                            LvalueRef::bind(__tmp_219.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_220 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_221 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday::weekday_indexed(LvalueRef::bind((a).clone()))
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_99(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_223: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_222: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_222,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_222.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_223 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_97(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_222.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_100(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_225: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_224: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_224,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_224.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_225 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_98(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_224.as_pointer()),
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
            operator_add_97(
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
            operator_sub_99(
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
            operator_add_98(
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
            operator_sub_100(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_add_101(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.const_cast();
    let n = n.const_cast();
    let m: Value<std_chrono_year_month> = Rc::new(RefCell::new({
        temporary!(__tmp_227: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_228: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_226: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_226,
                std_chrono_year_month::constructor_2(
                    __tmp_226.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_227 = Rc::new(RefCell::new({
                            std_chrono_year_month_weekday_last::year(LvalueRef::bind((a).clone()))
                        }))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_228 = Rc::new(RefCell::new({
                            std_chrono_year_month_weekday_last::month(LvalueRef::bind((a).clone()))
                        }))
                    ))
                )
            );
            operator_add_85(
                LvalueRef::bind(__tmp_226.as_pointer()),
                LvalueRef::bind((n).clone()),
            )
        }
    }));
    return {
        temporary!(__tmp_229: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_230: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_231: Value<std_chrono_weekday_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_229 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_230 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind(m.as_pointer()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_231 = Rc::new(RefCell::new({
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
pub fn operator_add_102(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_233: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_232: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_234: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_235: Value<std_chrono_weekday_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_232 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_233 = Rc::new(RefCell::new({
                                std_chrono_year_month_weekday_last::year(LvalueRef::bind(
                                    (a).clone(),
                                ))
                            }))
                        );
                        operator_add_83(
                            LvalueRef::bind(__tmp_233.as_pointer()),
                            LvalueRef::bind((n).clone()),
                        )
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_234 = Rc::new(RefCell::new({
                        std_chrono_year_month_weekday_last::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_235 = Rc::new(RefCell::new({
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
pub fn operator_sub_103(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_237: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_236: Value<std_chrono_duration_long__std_ratio_2629746__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_236,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    __tmp_236.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_237 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_2629746__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_101(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_236.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_104(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.const_cast();
    let n = n.const_cast();
    return {
        temporary!(__tmp_239: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_238: Value<std_chrono_duration_long__std_ratio_31556952__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_238,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    __tmp_238.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_239 = Rc::new(RefCell::new(
                            -({
                                std_chrono_duration_long__std_ratio_31556952__1__::count(
                                    LvalueRef::bind((n).clone()),
                                )
                            })
                        ))
                    ))
                )
            );
            operator_add_102(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_238.as_pointer()),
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
            operator_add_101(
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
            operator_sub_103(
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
            operator_add_102(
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
            operator_sub_104(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((n).clone()),
            )
        };
        this.write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_div_105(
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
pub fn operator_div_106(
    a: LvalueRef<Const<std_chrono_year_month>>,
    mut b: i32,
) -> std_chrono_year_month_day {
    let a = a.const_cast();
    return {
        temporary!(__tmp_240: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_241: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_242: Value<std_chrono_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_day> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_day::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_240 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_241 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_242,
                    std_chrono_day::constructor_2(__tmp_242.as_pointer(), b as u32)
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_div_107(
    a: LvalueRef<Const<std_chrono_year_month>>,
    b: LvalueRef<Const<std_chrono_weekday_indexed>>,
) -> std_chrono_year_month_weekday {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_243: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_244: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_243 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_244 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind((b).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_div_108(
    a: LvalueRef<Const<std_chrono_year_month>>,
    b: LvalueRef<Const<std_chrono_weekday_last>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_245: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_246: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_year_month_weekday_last> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_year_month_weekday_last::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_245 = Rc::new(RefCell::new({
                        std_chrono_year_month::year(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_246 = Rc::new(RefCell::new({
                        std_chrono_year_month::month(LvalueRef::bind((a).clone()))
                    }))
                )),
                LvalueRef::bind((b).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
libcc2rs::shared_static!(
    pub static January_109: Value<std_chrono_month> = Rc::new(RefCell::new({
        let __v: Value<std_chrono_month> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_chrono_month::constructor_2(__v.as_pointer(), 1_u32);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn operator_eq_110(
    a: LvalueRef<Const<std_chrono_leap_second>>,
    b: LvalueRef<Const<std_chrono_leap_second>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_eq_58(
            LvalueRef::bind(field_ptr!(a, date_)),
            LvalueRef::bind(field_ptr!(b, date_)),
        )
    };
}
pub fn operator_cmp_111(
    a: LvalueRef<Const<std_chrono_leap_second>>,
    b: LvalueRef<Const<std_chrono_leap_second>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_cmp_59(
            LvalueRef::bind(field_ptr!(a, date_)),
            LvalueRef::bind(field_ptr!(b, date_)),
        )
    };
}
pub fn operator_cmp_112(
    a: LvalueRef<Const<std_chrono_leap_second>>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_cmp_60(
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
pub fn __cpp2rust_check_thread_113(mut error: i32) {
    if error != 0 {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_system_error as ZeroInitialization>::zero_init());
                std_system_error::constructor_4(
                    __p.clone(),
                    error,
                    LvalueRef::bind(({ generic_category_75() }).const_cast()),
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
pub fn __cpp2rust_system_time_114(
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::Timespec {
    let time = time.const_cast();
    let left: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        temporary!(__tmp_248: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_247: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_247 = Rc::new(RefCell::new({
                    temporary!(
                        __tmp_248 = Rc::new(RefCell::new({ std_chrono_steady_clock::now() }))
                    );
                    operator_sub_57(
                        LvalueRef::bind((time).clone()),
                        LvalueRef::bind(__tmp_248.as_pointer()),
                    )
                }))
            );
            duration_cast_33(LvalueRef::bind(__tmp_247.as_pointer()))
        }
    }));
    let ns: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        temporary!(__tmp_250: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_249: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_249 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_250 = Rc::new(RefCell::new(  { std_chrono_system_clock::now ( ) }   )))) , )
                }))
            );
            duration_cast_33(LvalueRef::bind(__tmp_249.as_pointer()))
        }
    }));
    if {
        temporary!(__tmp_251: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::is_gt({
            temporary!(
                __tmp_251 = Rc::new(RefCell::new({
                    std_chrono_duration_long__std_ratio_1__1000000000__::zero()
                }))
            );
            operator_cmp_44(
                LvalueRef::bind(left.as_pointer()),
                LvalueRef::bind(__tmp_251.as_pointer()),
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
}pub fn __cpp2rust_deadline_115 ( time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let time = time.const_cast();
    return {
        temporary!(__tmp_252: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_253: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_252 = Rc::new(RefCell::new({ std_chrono_steady_clock::now() })));
            temporary!(
                __tmp_253 = Rc::new(RefCell::new({ ceil_48(LvalueRef::bind((time).clone()),) }))
            );
            operator_add_53(
                LvalueRef::bind(__tmp_252.as_pointer()),
                LvalueRef::bind(__tmp_253.as_pointer()),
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
            __cpp2rust_check_thread_113(libcc2rs::c_pthread_mutex_lock(field_ptr!(this, mutex_)))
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
                __cpp2rust_check_thread_113(libc::EPERM)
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
                __cpp2rust_check_thread_113(libc::EPERM)
            };
        }
        if field!(this, owns_).read() {
            {
                __cpp2rust_check_thread_113(libc::EDEADLK)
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
libcc2rs::shared_static!(
    pub static unique_116: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static nonexistent_117: Value<i32> = Rc::new(RefCell::new(1));
);
libcc2rs::shared_static!(
    pub static ambiguous_118: Value<i32> = Rc::new(RefCell::new(2));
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
        let first : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_256: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_255: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_254: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_254 = Rc::new(RefCell::new(  { temporary!(__tmp_255 = Rc::new(RefCell::new(  { temporary!(__tmp_256, std_chrono_year::constructor_2(__tmp_256.as_pointer(), year ) ); operator_div_105 ( LvalueRef ::bind ( __tmp_256.as_pointer() ) , LvalueRef ::bind ( January_109.with(|v| v.as_pointer()) ) , ) }   ))); operator_div_106 ( LvalueRef ::bind ( __tmp_255.as_pointer() ) , 1 , ) }   )))) , ) }   } )) ;
        if (field!(this, kind).read() as i32) == (('J' as i8) as i32) {
            let mut passed: bool = {
                temporary!(__tmp_257: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_chrono_year::is_leap(LvalueRef::bind(temporary!(
                        __tmp_257,
                        std_chrono_year::constructor_2(__tmp_257.as_pointer(), year)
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
            temporary!(__tmp_258: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_259: Value<std_chrono_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_258,
                    std_chrono_year::constructor_2(__tmp_258.as_pointer(), year)
                );
                temporary!(
                    __tmp_259,
                    std_chrono_month::constructor_2(
                        __tmp_259.as_pointer(),
                        field!(this, month).read() as u32
                    )
                );
                operator_div_105(
                    LvalueRef::bind(__tmp_258.as_pointer()),
                    LvalueRef::bind(__tmp_259.as_pointer()),
                )
            }
        }));
        object!(
            on,
            std_chrono_weekday::constructor_2(field!(this, day).read() as u32)
        );
        let found : Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new({ temporary!(__tmp_261: Value<std_chrono_weekday_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_260: Value<std_chrono_year_month_weekday_last > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_263: Value<std_chrono_weekday_indexed > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_262: Value<std_chrono_year_month_weekday > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));if   field!(this , week).read() == 5   {   { std_chrono_year_month_weekday_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(temporary!(__tmp_260 = Rc::new(RefCell::new(  { temporary!(__tmp_261 = Rc::new(RefCell::new(  { std_chrono_weekday :: operator_index_16 ( LvalueRef::bind(on .as_pointer() ) , last_82 .with(|rc| *rc.borrow()) , ) }   ))); operator_div_108 ( LvalueRef ::bind ( date .as_pointer() ) , LvalueRef ::bind ( __tmp_261.as_pointer() ) , ) }   )))) , ) }   } else {   { std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_262 = Rc::new(RefCell::new(  { temporary!(__tmp_263 = Rc::new(RefCell::new(  { std_chrono_weekday :: operator_index_15 ( LvalueRef::bind(on .as_pointer() ) ,   field!(this , week).read() as u32   , ) }   ))); operator_div_107 ( LvalueRef ::bind ( date .as_pointer() ) , LvalueRef ::bind ( __tmp_263.as_pointer() ) , ) }   )))) , ) }   } } )) ;
        return {
            temporary!(__tmp_264: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({
                std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(temporary!(
                    __tmp_264 = Rc::new(RefCell::new({
                        operator_sub_56(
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
            temporary!(__tmp_265: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                field!(this, standard_name).write(
                    (temporary!(__tmp_265, {
                        std_chrono___zone_rule::name(
                            LvalueRef::bind(this.clone()),
                            __tmp_265.as_pointer(),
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
            temporary!(__tmp_266: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                field!(this, summer_name).write(
                    (temporary!(__tmp_266, {
                        std_chrono___zone_rule::name(
                            LvalueRef::bind(this.clone()),
                            __tmp_266.as_pointer(),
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
            temporary!(__tmp_267: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(__tmp_267 = Rc::new(RefCell::new(0)))),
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
            temporary!(__tmp_272: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_271: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_270: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_269: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_268: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_chrono_year::to_i32(LvalueRef::bind(temporary!(
                    __tmp_268 = Rc::new(RefCell::new({
                        std_chrono_year_month_day::year(LvalueRef::bind(temporary!(
                            __tmp_269,
                            std_chrono_year_month_day::constructor_3(
                                __tmp_269.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_270 = Rc::new(RefCell::new({
                                        temporary!(__tmp_271, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__tmp_271.as_pointer(), LvalueRef::bind(temporary!(__tmp_272, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_272.as_pointer(), LvalueRef::bind(time .as_pointer() )) ) )) );
                                        floor_50(LvalueRef::bind(__tmp_271.as_pointer()))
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
                        temporary!(__tmp_277: Value<std_chrono_year > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_276: Value<std_chrono_year_month > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_275: Value<std_chrono_year_month_day > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_274: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_273: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                                temporary!(
                                    __tmp_273 = Rc::new(RefCell::new({
                                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_274 = Rc::new(RefCell::new(  { std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(temporary!(__tmp_275 = Rc::new(RefCell::new(  { temporary!(__tmp_276 = Rc::new(RefCell::new(  { temporary!(__tmp_277, std_chrono_year::constructor_2(__tmp_277.as_pointer(), y ) ); operator_div_105 ( LvalueRef ::bind ( __tmp_277.as_pointer() ) , LvalueRef ::bind ( January_109.with(|v| v.as_pointer()) ) , ) }   ))); operator_div_106 ( LvalueRef ::bind ( __tmp_276.as_pointer() ) , 1 , ) }   )))) , ) }   )))) , )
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
            temporary!(__tmp_278: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_278, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_278.as_pointer(), LvalueRef::bind(before .as_pointer() )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            field!(info, begin).write(__rhs)
        };
        {
            temporary!(__tmp_279: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_279, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_279.as_pointer(), LvalueRef::bind(after .as_pointer() )) ) )) ;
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
                temporary!(__tmp_281: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_280: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = {
                    temporary!(
                        __tmp_280,
                        std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                            __tmp_280.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_281 = Rc::new(RefCell::new(
                                    field!(this, summer_offset).read()
                                        - field!(this, standard_offset).read()
                                ))
                            ))
                        )
                    );
                    duration_cast_35(LvalueRef::bind(__tmp_280.as_pointer()))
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
                    let mut __tmp_282 = {
                        vec_elem!(
                            this,
                            text_,
                            field!(this, at_).with_mut(|__v| __v.postfix_inc())
                        )
                        .read()
                    };
                    (*name.borrow_mut()).append_chars(&[__tmp_282]);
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
                let mut __tmp_283 = {
                    vec_elem!(
                        this,
                        text_,
                        field!(this, at_).with_mut(|__v| __v.postfix_inc())
                    )
                    .read()
                };
                (*name.borrow_mut()).append_chars(&[__tmp_283]);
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
pub fn __zone_directory_119() -> Ptr<i8> {
    return Ptr::<i8>::from_string_literal(b"/usr/share/zoneinfo/");
}
pub fn __read_file_120(__return: Ptr<Vec<i8>>, name: LvalueRef<Const<Vec<i8>>>) {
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
            let mut __tmp_284 = { (chars).data() };
            let __s = (__tmp_284).with_slice(n, |__s| __s.to_vec());
            (*text.borrow_mut()).append_chars(&__s);
        };
    }
    libcc2rs::c_fclose((file).clone());
    __return.write((*text.borrow_mut()).take_chars());
    return;
}
pub fn operator_eq_121(
    a: LvalueRef<Const<std_chrono_time_zone>>,
    b: LvalueRef<Const<std_chrono_time_zone>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (&(*a.upgrade().deref()).name_) == (&(*b.upgrade().deref()).name_);
}
pub fn operator_cmp_122(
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
        return { basic_string_convert_123(LvalueRef::bind(field_ref!(this, name_).as_pointer())) };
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
        let _ = loading_124.with(|_| ());
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(
                loading_124.with(|v| v.as_pointer())
            ))
        );
        if field!(this, is_loaded_).read() {
            return;
        }
        field!(this, is_loaded_).write(true);
        object!(data, Vec<i8>, |data| {
            temporary!(__tmp_285: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_285 = Rc::new(RefCell::new({
                        let mut __tmp_286 = { { __zone_directory_119() } };
                        let mut __s = (__tmp_286).to_c_bytes();
                        __s.extend_from_slice(&(*this.upgrade().deref()).name_);
                        __s
                    }))
                );
                __read_file_120(data.clone(), LvalueRef::bind(__tmp_285.as_pointer()))
            }
        });
        if {
            temporary!(__tmp_288: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (((*data.borrow()).len() - 1) < 44_usize)
                || (!(match (temporary!(
                    __tmp_288 = Rc::new(RefCell::new({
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
                    (__tmp_287,) => (Ptr::<i8>::from_string_literal(b"TZif")).with_c_str(|__s| {
                        (*__tmp_287.upgrade().deref())
                            [..(*__tmp_287.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                }))
        } {
            {
                temporary!(__tmp_289: Value<std_chrono_time_zone_period > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::push_back(
                    (field_ptr!(this, periods_)).bind_lvalue(),
                    (temporary!(
                        __tmp_289 = Rc::new(RefCell::new(std_chrono_time_zone_period {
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
                        temporary!(__tmp_290: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            (*p.borrow_mut()).name = (temporary!(
                                __tmp_290 = Rc::new(RefCell::new({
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
                    temporary!(__tmp_291: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        field!(this, rule_).write(
                            (temporary!(
                                __tmp_291 = Rc::new(RefCell::new({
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
                    temporary!(__tmp_292: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        {
                            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                temporary!(
                                    __tmp_292 = Rc::new(RefCell::new({
                                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(field_ptr!(info , begin) ) , )
                                    }))
                                ),
                            ))
                        }
                    } < { field!(found, begin).read() })
                } {
                    {
                        temporary!(__tmp_293: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        let __rhs = {
                            let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_293, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_293.as_pointer(), LvalueRef::bind(field_ptr!(found , begin) )) ) )) ;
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
            temporary!(__tmp_294: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = if field!(found, begin).read() == (-9223372036854775807_i64 - 1_i64) {
                {
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::min ( )
                }
            } else {
                {
                    let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_294, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_294.as_pointer(), LvalueRef::bind(field_ptr!(found , begin) )) ) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            field!(info, begin).write(__rhs)
        };
        {
            temporary!(__tmp_295: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = if (i).wrapping_add(1_usize) == ((*this.upgrade().deref()).periods_).size()
            {
                {
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::max ( )
                }
            } else {
                {
                    let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_295, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_295.as_pointer(), LvalueRef::bind(field_ptr!( { ((*this .upgrade().deref()) . periods_ ).element( ( i ) . wrapping_add ( 1_usize )  ) }  , begin) )) ) )) ;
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
            temporary!(__tmp_296: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                temporary!(
                    __tmp_296,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                        __tmp_296.as_pointer(),
                        LvalueRef::bind(field_ptr!(found, save))
                    )
                );
                duration_cast_35(LvalueRef::bind(__tmp_296.as_pointer()))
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
pub fn operator_eq_125(
    a: LvalueRef<Const<std_chrono_time_zone_link>>,
    b: LvalueRef<Const<std_chrono_time_zone_link>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (&(*a.upgrade().deref()).name_) == (&(*b.upgrade().deref()).name_);
}
pub fn operator_cmp_126(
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
        return { basic_string_convert_123(LvalueRef::bind(field_ref!(this, name_).as_pointer())) };
    }
    pub fn target(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return {
            basic_string_convert_123(LvalueRef::bind(field_ref!(this, target_).as_pointer()))
        };
    }
}
libcc2rs::shared_static!(
    static loading_124: Value<std_mutex> = {
        let __static: Value<std_mutex> = Rc::new(RefCell::new({
            let __v: Value<std_mutex> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_mutex::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                loading_124.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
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
            __invoke_72(RvalueRef::bind(field_ptr!(this, f_)))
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
            __invoke_73(RvalueRef::bind(field_ptr!(this, f_)))
        };
    }
}
pub fn __cpp2rust_run_thread_127(mut main: AnyPtr) -> AnyPtr {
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
            __cpp2rust_check_thread_113 ( libcc2rs::c_pthread_create(   field_ptr!(field_ptr!(this , id_) , thread_)    ,  Ptr::<PthreadAttr>::null()  ,  FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_127)  ,  (  { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) }   ).to_any()  ) , )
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
            __cpp2rust_check_thread_113 ( libcc2rs::c_pthread_create(   field_ptr!(field_ptr!(this , id_) , thread_)    ,  Ptr::<PthreadAttr>::null()  ,  FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_127)  ,  (  { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) }   ).to_any()  ) , )
        };
        {
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        };
    }
}
pub fn operator_eq_128(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return a.thread_ == b.thread_;
}
pub fn operator_cmp_129(mut a: std_thread_id, mut b: std_thread_id) -> libcc2rs::StrongOrdering {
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
        return !({ operator_eq_128(field!(this, id_).read(), <std_thread_id>::default()) });
    }
    pub fn join(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_check_thread_113(
                if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
                    libcc2rs::c_pthread_join(
                        field!(field!(this, id_), thread_).read(),
                        Ptr::<AnyPtr>::null(),
                    )
                } else {
                    libc::EINVAL
                },
            )
        };
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn detach(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_check_thread_113(
                if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
                    libcc2rs::c_pthread_detach(field!(field!(this, id_), thread_).read())
                } else {
                    libc::EINVAL
                },
            )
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
            __cpp2rust_system_time_114(LvalueRef::bind((time).clone()))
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
            temporary!(__tmp_297: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            libcc2rs::is_lt({
                temporary!(__tmp_297 = Rc::new(RefCell::new({ std_chrono_steady_clock::now() })));
                operator_cmp_61(
                    LvalueRef::bind(__tmp_297.as_pointer()),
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
pub fn future_category_130() -> LvalueRef<Const<std_error_category>> {
    let _ = category_131.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_131.with(|v| v.as_pointer()), __base));
}
pub fn make_error_code_132(mut e: std_future_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            e as i32,
            LvalueRef::bind(({ future_category_130() }).const_cast()),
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
            temporary!(__tmp_300: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_299: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_298: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_logic_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_298 = Rc::new(RefCell::new({
                        let mut __s =
                            (Ptr::<i8>::from_string_literal(b"std::future_error: ")).to_c_bytes();
                        __s.extend_from_slice(
                            &(*temporary!(__tmp_299, {
                                std_error_code::message(
                                    LvalueRef::bind(temporary!(
                                        __tmp_300 =
                                            Rc::new(RefCell::new({ make_error_code_132(e,) }))
                                    )),
                                    __tmp_299.as_pointer(),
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
        field!(this, code_).write({ make_error_code_132(e) });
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
            temporary!(__tmp_301: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_int_::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_301,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                        __tmp_301.as_pointer(),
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
            temporary!(__tmp_303: Value<std_future_error > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_302: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (temporary!(
                __tmp_302 = Rc::new(RefCell::new({
                    temporary!(
                        __tmp_303,
                        std_future_error::constructor_1(
                            __tmp_303.as_pointer(),
                            std_future_errc_broken_promise
                        )
                    );
                    make_exception_ptr_133(ParameterObject::bind(__tmp_303.as_pointer()))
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
            temporary!(__tmp_304: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !(((*this.upgrade().deref()).exception_)
                == (*temporary!(__tmp_304 = Rc::new(RefCell::new(ExceptionPtr::default())))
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
                temporary!(__tmp_305: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                        temporary!(
                            __tmp_305 = Rc::new(RefCell::new({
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
            operator_eq_81(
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
            temporary!(__tmp_306: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            libcc2rs::is_lteq({
                temporary!(
                    __tmp_306 = Rc::new(RefCell::new({
                        std_chrono_duration_long__std_ratio_1__1__::zero()
                    }))
                );
                operator_cmp_43(
                    LvalueRef::bind((time).clone()),
                    LvalueRef::bind(__tmp_306.as_pointer()),
                )
            })
        } {
            return {
                temporary!(__tmp_307: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __object = field_ptr!(
                        ({ std___cpp2rust_future_int_::state(LvalueRef::bind(this.clone()),) })
                            .as_pointer(),
                        __base
                    );
                    temporary!(__tmp_307, std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_1(__tmp_307.as_pointer()) );
                    std___cpp2rust_future_base::wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_307.as_pointer() ) , )
                }
            };
        }
        return {
            temporary!(__tmp_308: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(
                    ({ std___cpp2rust_future_int_::state(LvalueRef::bind(this.clone()),) })
                        .as_pointer(),
                    __base
                );
                temporary!(
                    __tmp_308 = Rc::new(RefCell::new({
                        __cpp2rust_deadline_115(LvalueRef::bind((time).clone()))
                    }))
                );
                std___cpp2rust_future_base::wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_308.as_pointer() ) , )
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
            make_shared_80(field_ptr!(this, state_))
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
            temporary!(__tmp_309: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_future_int_::constructor_2(
                __return.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_309,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                        __tmp_309.as_pointer(),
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
            operator_eq_81(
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
            operator_eq_81(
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
    static category_131: Value<std___cpp2rust_future_category> = {
        let __static: Value<std___cpp2rust_future_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_future_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_future_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_131.with(Value::clone).as_pointer(),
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
        temporary!(__tmp_311: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_310: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (({
                let __object = field_ptr!(f.as_pointer(), __base);
                temporary!(
                    __tmp_310,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_3_2(
                        __tmp_310.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_311 = Rc::new(RefCell::new(0))))
                    )
                );
                std___cpp2rust_future_int_::wait_for_3_long_struct_std_ratio_1_(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_310.as_pointer()),
                )
            }) == std_future_status_timeout) as i32
        )
    };
    object!(setter, std_thread, |setter| {
        temporary!(__tmp_312: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_thread::constructor_2_2(
            setter.clone(),
            RvalueRef::bind(temporary!(
                __tmp_312 = Rc::new(RefCell::new(lambda!(
                    {
                        let p: Ptr<std_promise_int_> = p.as_pointer();
                    },
                    || {
                        {
                            temporary!(__tmp_313: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                temporary!(__tmp_313 = Rc::new(RefCell::new(3)));
                                std_promise_int_::set_value_8(
                                    LvalueRef::bind((p).clone()),
                                    RvalueRef::bind(__tmp_313.as_pointer()),
                                )
                            }
                        };
                    }
                )))
            )),
        )
    });
    'loop_: while {
        temporary!(__tmp_315: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_314: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            let __object = field_ptr!(f.as_pointer(), __base);
            temporary!(
                __tmp_314,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_2(
                    __tmp_314.as_pointer(),
                    LvalueRef::bind(temporary!(__tmp_315 = Rc::new(RefCell::new(0))))
                )
            );
            std___cpp2rust_future_int_::wait_for_3_long_struct_std_ratio_1_(
                LvalueRef::bind(__object),
                LvalueRef::bind(__tmp_314.as_pointer()),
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
pub fn make_exception_ptr_133(object: ParameterObject<std_future_error>) -> ExceptionPtr {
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
pub fn allocator_operator_EqualEqual_134(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_period>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_period>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_135(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_time_zone>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_time_zone>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_136(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_link>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_link>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_137(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_leap_second>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_leap_second>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn basic_string_convert_123(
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
pub fn char_traits_eq_68(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_67(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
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
            operator_cmp_122(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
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
            operator_cmp_126(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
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
libcc2rs::foreign_struct!(anon_65);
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
    let _ = num_21.with(|_| ());
    let _ = den_22.with(|_| ());
    let _ = num_24.with(|_| ());
    let _ = den_25.with(|_| ());
    let _ = is_steady_63.with(|_| ());
    let _ = is_steady_64.with(|_| ());
    let _ = npos_66.with(|_| ());
    let _ = last_82.with(|_| ());
    let _ = January_109.with(|_| ());
    let _ = unique_116.with(|_| ());
    let _ = nonexistent_117.with(|_| ());
    let _ = ambiguous_118.with(|_| ());
}
