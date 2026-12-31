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
    pub static memory_order_relaxed_0: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_relaxed));
);
libcc2rs::shared_static!(
    pub static memory_order_acquire_1: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_acquire));
);
libcc2rs::shared_static!(
    pub static memory_order_release_2: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_release));
);
libcc2rs::shared_static!(
    pub static memory_order_acq_rel_3: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_acq_rel));
);
libcc2rs::shared_static!(
    pub static memory_order_seq_cst_4: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_seq_cst));
);
pub fn atomic_thread_fence_5(mut _a0: std_memory_order) {
    ::libcc2rs::atomic_fence();
}
impl std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<f64>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_double_::constructor_2(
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
#[byte_size(8)]
pub struct std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_object_double_,
}
impl Upcast<std___cpp2rust_atomic_object_double_>
    for std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__>,
    ) -> Ptr<std___cpp2rust_atomic_object_double_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__>
    for std___cpp2rust_atomic_object_double_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_double_>,
    ) -> Ptr<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__>(offset_of_field!(std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__, __base)))
    }
}
impl std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> f64 {
        let this = this.const_cast();
        let value: Value<f64> = Rc::new(RefCell::new(
            (({
                std___cpp2rust_atomic_object_double_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            })
            .read()),
        ));
        (value.as_pointer()).write(::libcc2rs::atomic_load(
            ({
                std___cpp2rust_atomic_object_double_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
        ));
        return (*value.borrow());
    }
    pub fn compare_exchange_strong_8(
        this: LvalueRef<Self>,
        expected: LvalueRef<f64>,
        desired: f64,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = this.as_pointer();
        let expected = expected.as_pointer();
        let desired: Value<f64> = Rc::new(RefCell::new(desired));
        return ::libcc2rs::atomic_compare_exchange(
            ({
                std___cpp2rust_atomic_object_double_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
            (expected).clone(),
            (desired.as_pointer()).read(),
            |__a, __b| __a == __b,
        );
    }
}
impl Default for std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
                __base: <std___cpp2rust_atomic_object_double_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<P>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_P_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_object_P_,
}
impl Upcast<std___cpp2rust_atomic_object_P_>
    for std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__>,
    ) -> Ptr<std___cpp2rust_atomic_object_P_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__>
    for std___cpp2rust_atomic_object_P_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_P_>,
    ) -> Ptr<std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__>(
                offset_of_field!(
                    std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> P {
        let this = this.const_cast();
        let value: Value<P> = Rc::new(RefCell::new(
            (*({
                std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(field_ptr!(this, __base)))
            })
            .upgrade()
            .deref()),
        ));
        (value.as_pointer()).write(::libcc2rs::atomic_load(
            ({
                std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(field_ptr!(this, __base)))
            }),
        ));
        return (*value.borrow());
    }
    pub fn store(this: LvalueRef<Self>, value: P, mut _a1: std_memory_order) {
        let this = this.as_pointer();
        let value: Value<P> = Rc::new(RefCell::new(value));
        ::libcc2rs::atomic_store(
            ({
                std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(field_ptr!(this, __base)))
            }),
            (value.as_pointer()).read(),
        );
    }
    pub fn exchange(this: LvalueRef<Self>, value: P, mut _a1: std_memory_order) -> P {
        let this = this.as_pointer();
        let value: Value<P> = Rc::new(RefCell::new(value));
        let old: Value<P> = Rc::new(RefCell::new((*value.borrow())));
        (old.as_pointer()).write(::libcc2rs::atomic_exchange(
            ({
                std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(field_ptr!(this, __base)))
            }),
            (value.as_pointer()).read(),
        ));
        return (*old.borrow());
    }
    pub fn compare_exchange_strong_8(
        this: LvalueRef<Self>,
        expected: LvalueRef<P>,
        desired: P,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = this.as_pointer();
        let expected = expected.as_pointer();
        let desired: Value<P> = Rc::new(RefCell::new(desired));
        return ::libcc2rs::atomic_compare_exchange(
            ({
                std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(field_ptr!(this, __base)))
            }),
            (expected).clone(),
            (desired.as_pointer()).read(),
            ::libcc2rs::atomic_same_bytes,
        );
    }
}
impl std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<E>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_E_::constructor_2(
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
pub struct std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_object_E_,
}
impl Upcast<std___cpp2rust_atomic_object_E_>
    for std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__>,
    ) -> Ptr<std___cpp2rust_atomic_object_E_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__>
    for std___cpp2rust_atomic_object_E_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_E_>,
    ) -> Ptr<std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__>(
                offset_of_field!(
                    std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> E {
        let this = this.const_cast();
        let value: Value<E> = Rc::new(RefCell::new(
            (({
                std___cpp2rust_atomic_object_E_::__object(LvalueRef::bind(field_ptr!(this, __base)))
            })
            .read()),
        ));
        (value.as_pointer()).write(::libcc2rs::atomic_load(
            ({
                std___cpp2rust_atomic_object_E_::__object(LvalueRef::bind(field_ptr!(this, __base)))
            }),
        ));
        return (*value.borrow());
    }
    pub fn to_E(this: LvalueRef<Const<Self>>) -> E {
        let this = this.const_cast();
        return ({
            std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__::load(
                LvalueRef::bind(this.clone()),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
    }
    pub fn store(this: LvalueRef<Self>, value: E, mut _a1: std_memory_order) {
        let this = this.as_pointer();
        let value: Value<E> = Rc::new(RefCell::new(value));
        ::libcc2rs::atomic_store(
            ({
                std___cpp2rust_atomic_object_E_::__object(LvalueRef::bind(field_ptr!(this, __base)))
            }),
            (value.as_pointer()).read(),
        );
    }
}
impl Default for std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
                __base: <std___cpp2rust_atomic_object_E_>::default(),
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
libcc2rs::shared_static!(
    pub static is_always_lock_free_9: Value<bool> = Rc::new(RefCell::new(true));
);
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
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
    }
    pub fn store(this: LvalueRef<Self>, mut value: i32, mut _a1: std_memory_order) {
        let this = this.as_pointer();
        ::libcc2rs::atomic_store(
            ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
            value,
        );
    }
    pub fn exchange(this: LvalueRef<Self>, mut value: i32, mut _a1: std_memory_order) -> i32 {
        let this = this.as_pointer();
        return ::libcc2rs::atomic_exchange(
            ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
            value,
        );
    }
    pub fn compare_exchange_strong_8(
        this: LvalueRef<Self>,
        expected: LvalueRef<i32>,
        mut desired: i32,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = this.as_pointer();
        let expected = expected.as_pointer();
        return ::libcc2rs::atomic_compare_exchange(
            ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
            (expected).clone(),
            desired,
            |__a, __b| __a == __b,
        );
    }
    pub fn compare_exchange_weak_11(
        this: LvalueRef<Self>,
        expected: LvalueRef<i32>,
        mut desired: i32,
        mut _a2: std_memory_order,
        mut _a3: std_memory_order,
    ) -> bool {
        let this = this.as_pointer();
        let expected = expected.as_pointer();
        return ({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::compare_exchange_strong_8 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (expected ).clone() ) , desired , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , )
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
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
                LvalueRef::bind(this.clone()),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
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
impl std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<u64>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_unsigned_long_::constructor_2(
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
#[byte_size(8)]
pub struct std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_object_unsigned_long_,
}
impl Upcast<std___cpp2rust_atomic_object_unsigned_long_>
    for std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    fn upcast(
        __p: Ptr< std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ >,
    ) -> Ptr<std___cpp2rust_atomic_object_unsigned_long_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl
    Downcast<
        std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    > for std___cpp2rust_atomic_object_unsigned_long_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_unsigned_long_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>(offset_of_field!(std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__, __base)))
    }
}
impl std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn is_lock_free(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> u64 {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load(
            ({
                std___cpp2rust_atomic_object_unsigned_long_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
        );
    }
    pub fn store(this: LvalueRef<Self>, mut value: u64, mut _a1: std_memory_order) {
        let this = this.as_pointer();
        ::libcc2rs::atomic_store(
            ({
                std___cpp2rust_atomic_object_unsigned_long_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
            value,
        );
    }
}
impl Default
    for std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    fn default() -> Self {
        {
            std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ { __base : <std___cpp2rust_atomic_object_unsigned_long_ >::default() , }
        }
    }
}
impl std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<Ptr<S>>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_S_ptr_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_object_S_ptr_,
}
impl Upcast<std___cpp2rust_atomic_object_S_ptr_>
    for std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__>,
    ) -> Ptr<std___cpp2rust_atomic_object_S_ptr_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__>
    for std___cpp2rust_atomic_object_S_ptr_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_S_ptr_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__>(offset_of_field!(std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__, __base)))
    }
}
impl std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> Ptr<S> {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load(
            ({
                std___cpp2rust_atomic_object_S_ptr_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
        );
    }
    pub fn store(this: LvalueRef<Self>, mut value: Ptr<S>, mut _a1: std_memory_order) {
        let this = this.as_pointer();
        ::libcc2rs::atomic_store(
            ({
                std___cpp2rust_atomic_object_S_ptr_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
            (value).clone(),
        );
    }
}
impl Default for std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
                __base: <std___cpp2rust_atomic_object_S_ptr_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<Ptr<i32>>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_int_ptr_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_object_int_ptr_,
}
impl Upcast<std___cpp2rust_atomic_object_int_ptr_>
    for std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__>,
    ) -> Ptr<std___cpp2rust_atomic_object_int_ptr_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__>
    for std___cpp2rust_atomic_object_int_ptr_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_int_ptr_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__>(offset_of_field!(std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__, __base)))
    }
}
impl std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> Ptr<i32> {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load(
            ({
                std___cpp2rust_atomic_object_int_ptr_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
        );
    }
    pub fn to_pmuti32(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::load(
                LvalueRef::bind(this.clone()),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
    }
    pub fn compare_exchange_strong_8(
        this: LvalueRef<Self>,
        expected: LvalueRef<Ptr<i32>>,
        mut desired: Ptr<i32>,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = this.as_pointer();
        let expected = expected.as_pointer();
        return ::libcc2rs::atomic_compare_exchange(
            ({
                std___cpp2rust_atomic_object_int_ptr_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
            (expected).clone(),
            desired,
            |__a, __b| __a == __b,
        );
    }
}
impl Default for std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
                __base: <std___cpp2rust_atomic_object_int_ptr_>::default(),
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
    pub fn fetch_sub(this: LvalueRef<Self>, mut n: i32, mut _a1: std_memory_order) -> i32 {
        let this = this.as_pointer();
        return {
            let __p = ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
            let __a = n;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_sub(__a)).0
        };
    }
    pub fn fetch_or(this: LvalueRef<Self>, mut n: i32, mut _a1: std_memory_order) -> i32 {
        let this = this.as_pointer();
        return {
            let __p = ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
            let __a = n;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v | __a).0
        };
    }
    pub fn fetch_xor(this: LvalueRef<Self>, mut n: i32, mut _a1: std_memory_order) -> i32 {
        let this = this.as_pointer();
        return {
            let __p = ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
            let __a = n;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v ^ __a).0
        };
    }
    pub fn operator_post_inc_8(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_add(
                LvalueRef::bind(this.clone()),
                1,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
    }
    pub fn operator_post_dec_9(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_sub(
                LvalueRef::bind(this.clone()),
                1,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
    }
    pub fn operator_inc_10(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            let __p = ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
            let __a = 1;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_add(__a)).1
        };
    }
    pub fn operator_dec_11(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            let __p = ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
            let __a = 1;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_sub(__a)).1
        };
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
    pub fn operator_bitand_assign(this: LvalueRef<Self>, mut n: i32) -> i32 {
        let this = this.as_pointer();
        return {
            let __p = ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
            let __a = n;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v & __a).1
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
impl std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<u64>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind((value ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base:
        std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
}
impl
    Upcast<std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>
    for std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    fn upcast(
        __p: Ptr< std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ >,
    ) -> Ptr<std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>
    {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl
    Downcast<
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    > for std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    fn downcast(
        __p: Ptr< std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ >,
    ) -> Ptr<
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    > {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>(offset_of_field!(std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_unsigned_long_>
    for std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    fn upcast(
        __p: Ptr< std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ >,
    ) -> Ptr<std___cpp2rust_atomic_object_unsigned_long_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl
    Downcast<
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    > for std___cpp2rust_atomic_object_unsigned_long_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_unsigned_long_>,
    ) -> Ptr<
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    > {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>(offset_of_field!(std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__, __base)).derived_ptr::<std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>(offset_of_field!(std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__, __base)))
    }
}
impl std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn fetch_add(this: LvalueRef<Self>, mut n: u64, mut _a1: std_memory_order) -> u64 {
        let this = this.as_pointer();
        return {
            let __p = ({
                std___cpp2rust_atomic_object_unsigned_long_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
            let __a = n;
            ::libcc2rs::atomic_update(__p, |__v: u64| __v.wrapping_add(__a)).0
        };
    }
}
impl Default
    for std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    fn default() -> Self {
        {
            std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ { __base : <std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ >::default() , }
        }
    }
}
impl std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<Ptr<S>>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
}
impl Upcast<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__>
    for std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>
    for std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__>,
    ) -> Ptr<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>(offset_of_field!(std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_S_ptr_>
    for std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>,
    ) -> Ptr<std___cpp2rust_atomic_object_S_ptr_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>
    for std___cpp2rust_atomic_object_S_ptr_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_S_ptr_>,
    ) -> Ptr<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__>(offset_of_field!(std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__, __base)).derived_ptr::<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>(offset_of_field!(std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__, __base)))
    }
}
impl std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ { __base : <std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ >::default() , }
        }
    }
}
impl std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<Ptr<i32>>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind((value ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
}
impl Upcast<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__>
    for std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>
    for std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__>,
    ) -> Ptr<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>(offset_of_field!(std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_int_ptr_>
    for std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>,
    ) -> Ptr<std___cpp2rust_atomic_object_int_ptr_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>
    for std___cpp2rust_atomic_object_int_ptr_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_int_ptr_>,
    ) -> Ptr<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__>(offset_of_field!(std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__, __base)).derived_ptr::<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>(offset_of_field!(std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__, __base)))
    }
}
impl std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn fetch_add(this: LvalueRef<Self>, mut n: isize, mut _a1: std_memory_order) -> Ptr<i32> {
        let this = this.as_pointer();
        let value: Value<Ptr<i32>> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::load(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    memory_order_seq_cst_4.with(|rc| *rc.borrow()),
                )
            }),
        ));
        'loop_: while !({
            std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::compare_exchange_strong_8 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( value .as_pointer() ) , { (*value.borrow()) . offset ( ( n ) as isize )  } , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , )
        }) {}
        return (*value.borrow()).clone();
    }
    pub fn fetch_sub(this: LvalueRef<Self>, mut n: isize, mut _a1: std_memory_order) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::fetch_add(
                LvalueRef::bind(this.clone()),
                -n,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
    }
    pub fn operator_post_inc_5(this: LvalueRef<Self>, mut _a0: i32) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::fetch_add(
                LvalueRef::bind(this.clone()),
                1_isize,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
    }
    pub fn operator_inc_7(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ( { std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::fetch_add ( LvalueRef::bind(this.clone()) , 1_isize , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , ) } ) . offset ( ( 1 ) as isize ) ;
    }
}
impl Default for std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ { __base : <std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ >::default() , }
        }
    }
}
impl std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<f64>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__::constructor_2_1(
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
#[byte_size(8)]
pub struct std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__,
}
impl Upcast<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__>
    for std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>,
    ) -> Ptr<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>
    for std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__>,
    ) -> Ptr<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>(offset_of_field!(std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_double_>
    for std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>,
    ) -> Ptr<std___cpp2rust_atomic_object_double_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>
    for std___cpp2rust_atomic_object_double_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_double_>,
    ) -> Ptr<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__>(offset_of_field!(std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__, __base)).derived_ptr::<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>(offset_of_field!(std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__, __base)))
    }
}
impl std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn fetch_add(this: LvalueRef<Self>, mut n: f64, mut _a1: std_memory_order) -> f64 {
        let this = this.as_pointer();
        let value: Value<f64> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__::load(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    memory_order_seq_cst_4.with(|rc| *rc.borrow()),
                )
            }),
        ));
        'loop_: while !({
            std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__::compare_exchange_strong_8 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( value .as_pointer() ) , { ( (*value.borrow()) + n )  } , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , )
        }) {}
        return (*value.borrow());
    }
    pub fn fetch_sub(this: LvalueRef<Self>, mut n: f64, mut _a1: std_memory_order) -> f64 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__::fetch_add(
                LvalueRef::bind(this.clone()),
                -n,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
    }
    pub fn operator_add_assign(this: LvalueRef<Self>, mut n: f64) -> f64 {
        let this = this.as_pointer();
        return (({
            std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__::fetch_add(
                LvalueRef::bind(this.clone()),
                n,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        }) + n);
    }
}
impl Default for std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ { __base : <std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ >::default() , }
        }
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
#[byte_size(8)]
pub struct std___cpp2rust_atomic_object_unsigned_long_ {
    #[offset(0)]
    value_: u64,
}
impl std___cpp2rust_atomic_object_unsigned_long_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<u64>) {
        let value = value.as_pointer();
        field!(this, value_).write((value.read()));
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<u64> {
        let this = this.const_cast();
        return (field_ptr!(this, value_));
    }
}
impl Default for std___cpp2rust_atomic_object_unsigned_long_ {
    fn default() -> Self {
        { std___cpp2rust_atomic_object_unsigned_long_ { value_: 0_u64 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_object_S_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<S>,
}
impl std___cpp2rust_atomic_object_S_ptr_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<Ptr<S>>) {
        let value = value.as_pointer();
        field!(this, value_).write((value.read()));
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<Ptr<S>> {
        let this = this.const_cast();
        return (field_ptr!(this, value_));
    }
}
impl Default for std___cpp2rust_atomic_object_S_ptr_ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_object_S_ptr_ {
                value_: Ptr::<S>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_object_double_ {
    #[offset(0)]
    value_: f64,
}
impl std___cpp2rust_atomic_object_double_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<f64>) {
        let value = value.as_pointer();
        field!(this, value_).write((value.read()));
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<f64> {
        let this = this.const_cast();
        return (field_ptr!(this, value_));
    }
}
impl Default for std___cpp2rust_atomic_object_double_ {
    fn default() -> Self {
        { std___cpp2rust_atomic_object_double_ { value_: 0_f64 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_object_int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<i32>,
}
impl std___cpp2rust_atomic_object_int_ptr_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<Ptr<i32>>) {
        let value = value.as_pointer();
        field!(this, value_).write((value.read()));
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<Ptr<i32>> {
        let this = this.const_cast();
        return (field_ptr!(this, value_));
    }
}
impl Default for std___cpp2rust_atomic_object_int_ptr_ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_object_int_ptr_ {
                value_: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_object_P_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: P,
}
impl std___cpp2rust_atomic_object_P_ {
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<P>) {
        let value = value.as_pointer();
        field!(this, value_).write(value.read());
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<P> {
        let this = this.const_cast();
        return (field_ptr!(this, value_));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_atomic_object_E_ {
    #[offset(0)]
    #[byte_size(4)]
    value_: E,
}
impl std___cpp2rust_atomic_object_E_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<E>) {
        let value = value.as_pointer();
        field!(this, value_).write((value.read()));
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<E> {
        let this = this.const_cast();
        return (field_ptr!(this, value_));
    }
}
impl Default for std___cpp2rust_atomic_object_E_ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_object_E_ {
                value_: <E>::default(),
            }
        }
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
    pub fn operator_assign_5(this: LvalueRef<Self>, mut value: bool) -> bool {
        let this = this.as_pointer();
        ({
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::store(
                LvalueRef::bind(field_ptr!(this, __base)),
                value,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
        return value;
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
    pub fn operator_assign_5(this: LvalueRef<Self>, mut value: i32) -> i32 {
        let this = this.as_pointer();
        ({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::store(
                LvalueRef::bind(field_ptr!(field_ptr!(this, __base), __base)),
                value,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
        return value;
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
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_atomic_unsigned_long_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base:
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
}
impl
    Upcast<
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    > for std_atomic_unsigned_long_
{
    fn upcast(
        __p: Ptr<std_atomic_unsigned_long_>,
    ) -> Ptr<
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    > {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_atomic_unsigned_long_>
    for std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    fn downcast(
        __p: Ptr< std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ >,
    ) -> Ptr<std_atomic_unsigned_long_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_atomic_unsigned_long_>(offset_of_field!(
                std_atomic_unsigned_long_,
                __base
            ))
        })
    }
}
impl
    Upcast<std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>
    for std_atomic_unsigned_long_
{
    fn upcast(
        __p: Ptr<std_atomic_unsigned_long_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>
    {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_atomic_unsigned_long_>
    for std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    fn downcast(
        __p: Ptr< std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ >,
    ) -> Ptr<std_atomic_unsigned_long_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>(offset_of_field!(std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__, __base)).derived_ptr::<std_atomic_unsigned_long_>(offset_of_field!(std_atomic_unsigned_long_, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_unsigned_long_> for std_atomic_unsigned_long_ {
    fn upcast(
        __p: Ptr<std_atomic_unsigned_long_>,
    ) -> Ptr<std___cpp2rust_atomic_object_unsigned_long_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std_atomic_unsigned_long_> for std___cpp2rust_atomic_object_unsigned_long_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_unsigned_long_>,
    ) -> Ptr<std_atomic_unsigned_long_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>(offset_of_field!(std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__, __base)).derived_ptr::<std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>(offset_of_field!(std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__, __base)).derived_ptr::<std_atomic_unsigned_long_>(offset_of_field!(std_atomic_unsigned_long_, __base)))
    }
}
impl std_atomic_unsigned_long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: u64) {
        let value: Value<u64> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind(value .as_pointer() )) ;
    }
}
impl Default for std_atomic_unsigned_long_ {
    fn default() -> Self {
        {
            std_atomic_unsigned_long_ { __base : <std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_atomic_S_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
}
impl Upcast<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>
    for std_atomic_S_ptr_
{
    fn upcast(
        __p: Ptr<std_atomic_S_ptr_>,
    ) -> Ptr<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_atomic_S_ptr_>
    for std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>,
    ) -> Ptr<std_atomic_S_ptr_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_atomic_S_ptr_>(offset_of_field!(std_atomic_S_ptr_, __base))
        })
    }
}
impl Upcast<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__>
    for std_atomic_S_ptr_
{
    fn upcast(
        __p: Ptr<std_atomic_S_ptr_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_atomic_S_ptr_>
    for std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__>,
    ) -> Ptr<std_atomic_S_ptr_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>(offset_of_field!(std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__, __base)).derived_ptr::<std_atomic_S_ptr_>(offset_of_field!(std_atomic_S_ptr_, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_S_ptr_> for std_atomic_S_ptr_ {
    fn upcast(__p: Ptr<std_atomic_S_ptr_>) -> Ptr<std___cpp2rust_atomic_object_S_ptr_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std_atomic_S_ptr_> for std___cpp2rust_atomic_object_S_ptr_ {
    fn downcast(__p: Ptr<std___cpp2rust_atomic_object_S_ptr_>) -> Ptr<std_atomic_S_ptr_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__>(offset_of_field!(std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__, __base)).derived_ptr::<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>(offset_of_field!(std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__, __base)).derived_ptr::<std_atomic_S_ptr_>(offset_of_field!(std_atomic_S_ptr_, __base)))
    }
}
impl std_atomic_S_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: Ptr<S>) {
        let value: Value<Ptr<S>> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
    pub fn operator_assign_5(this: LvalueRef<Self>, mut value: Ptr<S>) -> Ptr<S> {
        let this = this.as_pointer();
        ({
            std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__::store(
                LvalueRef::bind(field_ptr!(field_ptr!(this, __base), __base)),
                (value).clone(),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
        return value;
    }
}
impl Default for std_atomic_S_ptr_ {
    fn default() -> Self {
        {
            std_atomic_S_ptr_ { __base : <std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_atomic_double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__,
}
impl Upcast<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>
    for std_atomic_double_
{
    fn upcast(
        __p: Ptr<std_atomic_double_>,
    ) -> Ptr<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_atomic_double_>
    for std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>,
    ) -> Ptr<std_atomic_double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_atomic_double_>(offset_of_field!(std_atomic_double_, __base))
        })
    }
}
impl Upcast<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__>
    for std_atomic_double_
{
    fn upcast(
        __p: Ptr<std_atomic_double_>,
    ) -> Ptr<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_atomic_double_>
    for std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__>,
    ) -> Ptr<std_atomic_double_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>(offset_of_field!(std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__, __base)).derived_ptr::<std_atomic_double_>(offset_of_field!(std_atomic_double_, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_double_> for std_atomic_double_ {
    fn upcast(__p: Ptr<std_atomic_double_>) -> Ptr<std___cpp2rust_atomic_object_double_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std_atomic_double_> for std___cpp2rust_atomic_object_double_ {
    fn downcast(__p: Ptr<std___cpp2rust_atomic_object_double_>) -> Ptr<std_atomic_double_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__>(offset_of_field!(std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__, __base)).derived_ptr::<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>(offset_of_field!(std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__, __base)).derived_ptr::<std_atomic_double_>(offset_of_field!(std_atomic_double_, __base)))
    }
}
impl std_atomic_double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: f64) {
        let value: Value<f64> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
}
impl Default for std_atomic_double_ {
    fn default() -> Self {
        {
            std_atomic_double_ { __base : <std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_atomic_int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
}
impl Upcast<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>
    for std_atomic_int_ptr_
{
    fn upcast(
        __p: Ptr<std_atomic_int_ptr_>,
    ) -> Ptr<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_atomic_int_ptr_>
    for std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>,
    ) -> Ptr<std_atomic_int_ptr_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_atomic_int_ptr_>(offset_of_field!(std_atomic_int_ptr_, __base))
        })
    }
}
impl Upcast<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__>
    for std_atomic_int_ptr_
{
    fn upcast(
        __p: Ptr<std_atomic_int_ptr_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_atomic_int_ptr_>
    for std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__>,
    ) -> Ptr<std_atomic_int_ptr_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>(offset_of_field!(std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__, __base)).derived_ptr::<std_atomic_int_ptr_>(offset_of_field!(std_atomic_int_ptr_, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_int_ptr_> for std_atomic_int_ptr_ {
    fn upcast(__p: Ptr<std_atomic_int_ptr_>) -> Ptr<std___cpp2rust_atomic_object_int_ptr_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std_atomic_int_ptr_> for std___cpp2rust_atomic_object_int_ptr_ {
    fn downcast(__p: Ptr<std___cpp2rust_atomic_object_int_ptr_>) -> Ptr<std_atomic_int_ptr_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__>(offset_of_field!(std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__, __base)).derived_ptr::<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>(offset_of_field!(std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__, __base)).derived_ptr::<std_atomic_int_ptr_>(offset_of_field!(std_atomic_int_ptr_, __base)))
    }
}
impl std_atomic_int_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: Ptr<i32>) {
        let value: Value<Ptr<i32>> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind(value .as_pointer() )) ;
    }
}
impl Default for std_atomic_int_ptr_ {
    fn default() -> Self {
        {
            std_atomic_int_ptr_ { __base : <std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ >::default() , }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_atomic_P_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__,
}
impl Upcast<std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__> for std_atomic_P_ {
    fn upcast(
        __p: Ptr<std_atomic_P_>,
    ) -> Ptr<std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_atomic_P_> for std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__>,
    ) -> Ptr<std_atomic_P_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_atomic_P_>(offset_of_field!(std_atomic_P_, __base))
        })
    }
}
impl Upcast<std___cpp2rust_atomic_object_P_> for std_atomic_P_ {
    fn upcast(__p: Ptr<std_atomic_P_>) -> Ptr<std___cpp2rust_atomic_object_P_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_atomic_P_> for std___cpp2rust_atomic_object_P_ {
    fn downcast(__p: Ptr<std___cpp2rust_atomic_object_P_>) -> Ptr<std_atomic_P_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__>(
                offset_of_field!(
                    std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__,
                    __base
                ),
            )
            .derived_ptr::<std_atomic_P_>(offset_of_field!(std_atomic_P_, __base))
        })
    }
}
impl std_atomic_P_ {
    pub fn constructor_2(this: Ptr<Self>, value: P) {
        let value: Value<P> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_atomic_E_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__,
}
impl Upcast<std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__> for std_atomic_E_ {
    fn upcast(
        __p: Ptr<std_atomic_E_>,
    ) -> Ptr<std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_atomic_E_> for std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__>,
    ) -> Ptr<std_atomic_E_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_atomic_E_>(offset_of_field!(std_atomic_E_, __base))
        })
    }
}
impl Upcast<std___cpp2rust_atomic_object_E_> for std_atomic_E_ {
    fn upcast(__p: Ptr<std_atomic_E_>) -> Ptr<std___cpp2rust_atomic_object_E_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_atomic_E_> for std___cpp2rust_atomic_object_E_ {
    fn downcast(__p: Ptr<std___cpp2rust_atomic_object_E_>) -> Ptr<std_atomic_E_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__>(
                offset_of_field!(
                    std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__,
                    __base
                ),
            )
            .derived_ptr::<std_atomic_E_>(offset_of_field!(std_atomic_E_, __base))
        })
    }
}
impl std_atomic_E_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: E) {
        let value: Value<E> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
    pub fn operator_assign_5(this: LvalueRef<Self>, mut value: E) -> E {
        let this = this.as_pointer();
        ({
            std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__::store(
                LvalueRef::bind(field_ptr!(this, __base)),
                value,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        });
        return value;
    }
}
impl Default for std_atomic_E_ {
    fn default() -> Self {
        {
            std_atomic_E_ {
                __base: <std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__>::default(
                ),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_atomic_flag {
    #[offset(0)]
    value_: bool,
}
impl std_atomic_flag {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: i32) {
        field!(this, value_).write(false);
    }
    pub fn test_and_set(this: LvalueRef<Self>, mut _a0: std_memory_order) -> bool {
        let this = this.as_pointer();
        return ::libcc2rs::atomic_exchange((field_ptr!(this, value_)), true);
    }
    pub fn clear(this: LvalueRef<Self>, mut _a0: std_memory_order) {
        let this = this.as_pointer();
        ::libcc2rs::atomic_store((field_ptr!(this, value_)), false);
    }
    pub fn test(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load((field_ptr!(this, value_)));
    }
    pub fn wait(this: LvalueRef<Const<Self>>, mut old: bool, mut _a1: std_memory_order) {
        let this = this.const_cast();
        'loop_: while ((({
            std_atomic_flag::test(
                LvalueRef::bind(this.clone()),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        }) as i32)
            == (old as i32))
        {
            {
                libcc2rs::yield_turn();
                0
            };
        }
    }
    pub fn notify_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn notify_all(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl Default for std_atomic_flag {
    fn default() -> Self {
        { std_atomic_flag { value_: false } }
    }
}
pub fn atomic_store_14(mut a: Ptr<std_atomic_unsigned_long_>, mut value: u64) {
    ({
        std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__::store ( LvalueRef::bind(field_ptr!(field_ptr!(a , __base) , __base) ) , value , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , )
    });
}
pub fn atomic_load_15(mut a: Ptr<std_atomic_unsigned_long_>) -> u64 {
    return ({
        std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__::load ( LvalueRef::bind(field_ptr!(field_ptr!(a , __base) , __base) ) , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , )
    });
}
pub fn atomic_fetch_add_16(mut a: Ptr<std_atomic_unsigned_long_>, mut n: u64) -> u64 {
    return ({
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__::fetch_add ( LvalueRef::bind(field_ptr!(a , __base) ) , n , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , )
    });
}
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
impl std_shared_ptr_std_atomic_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std_atomic_int_>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(
            ({
                std_shared_ptr_std_atomic_int__::__new_block_40_struct_std_atomic_int_(
                    (p).clone(),
                    FalseType,
                )
            }),
        );
        ({
            std_shared_ptr_std_atomic_int__::__share_this_44_struct_std_atomic_int_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_atomic_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_atomic_int_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_atomic_int__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<std_atomic_int_> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std_atomic_int_> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    fn __new_block_40_struct_std_atomic_int_(
        mut p: Ptr<std_atomic_int_>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((4usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p = Ptr::alloc(
                        <std___pointer_block_std_atomic_int__ as ZeroInitialization>::zero_init(),
                    );
                    std___pointer_block_std_atomic_int__::constructor_1(__p.clone(), (p).clone());
                    __p
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                p.delete();
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_struct_std_atomic_int__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std_atomic_int_>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_struct_std_atomic_int_(this: LvalueRef<Self>, mut p: Ptr<std_atomic_int_>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std_atomic_int__::__share_43_struct_std_atomic_int__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_std_atomic_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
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
pub struct std___pointer_block_std_atomic_int__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std_atomic_int_>,
}
impl std___pointer_block_std_atomic_int__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_atomic_int__>(
            c"St15__pointer_blockISt6atomicIiEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_atomic_int__>(
                offset_of_field!(std___pointer_block_std_atomic_int__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_atomic_int__>() {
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
            let __p = (__this).derived_ptr::<std___pointer_block_std_atomic_int__>(
                offset_of_field!(std___pointer_block_std_atomic_int__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_atomic_int__>(
                offset_of_field!(std___pointer_block_std_atomic_int__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_atomic_int__::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_std_atomic_int__>(
                    offset_of_field!(std___pointer_block_std_atomic_int__, __base),
                ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_std_atomic_int__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_atomic_int__ {
    fn upcast(__p: Ptr<std___pointer_block_std_atomic_int__>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_std_atomic_int__> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_std_atomic_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_std_atomic_int__>(offset_of_field!(
                std___pointer_block_std_atomic_int__,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_std_atomic_int__ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___pointer_block_std_atomic_int__>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_std_atomic_int__ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_atomic_int__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_atomic_int__ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std_atomic_int__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_atomic_int__ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std_atomic_int_>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_std_atomic_int__::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.pointer_.clone()).delete();
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std_atomic_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_std_atomic_int__::__VTABLE_0));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std_atomic_int__>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_std_atomic_int__::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_std_atomic_int__ {}
pub fn make_shared_17(__return: Ptr<std_shared_ptr_std_atomic_int__>, args: RvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<std_atomic_int_> = {
        let __p = Ptr::alloc(<std_atomic_int_ as ZeroInitialization>::zero_init());
        std_atomic_int_::constructor_2(__p.clone(), (args.read()));
        __p
    };
    std_shared_ptr_std_atomic_int__::constructor_3_1(__return.clone(), (p).clone());
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl P {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32, mut b: i32) {
        field!(this, x).write(a);
        field!(this, y).write(b);
    }
}
pub type E = i32;
pub const E_A: E = 0;
pub const E_B: E = 1;
libcc2rs::shared_static!(
    pub static g_18: Value<std_atomic_int_> = Rc::new(RefCell::new({
        let __v: Value<std_atomic_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_atomic_int_::constructor_2(__v.as_pointer(), 1);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
libcc2rs::shared_static!(
    pub static flag_19: Value<std_atomic_bool_> =
        Rc::new(RefCell::new(<std_atomic_bool_>::default()));
);
libcc2rs::shared_static!(
    pub static fl_20: Value<std_atomic_flag> = Rc::new(RefCell::new({
        let __v: Value<std_atomic_flag> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_atomic_flag::constructor_2(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
libcc2rs::shared_static!(
    pub static ul_21: Value<std_atomic_unsigned_long_> = Rc::new(RefCell::new({
        let __v: Value<std_atomic_unsigned_long_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_atomic_unsigned_long_::constructor_2(__v.as_pointer(), 5_u64);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct S {
    #[offset(0)]
    #[byte_size(4)]
    pub refs: std_atomic_int_,
    #[offset(4)]
    #[byte_size(1)]
    pub dirty: std_atomic_bool_,
    #[offset(8)]
    #[byte_size(8)]
    pub next: std_atomic_S_ptr_,
}
impl S {
    pub fn touch(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        std_atomic_bool_::operator_assign_5(LvalueRef::bind(field_ptr!(this, dirty)), true);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_atomic_int_::constructor_2(field_ptr!(this, refs), 1);
        std_atomic_bool_::constructor_2(field_ptr!(this, dirty), false);
        std_atomic_S_ptr_::constructor_2(field_ptr!(this, next), Ptr::<S>::null());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_add(
            LvalueRef::bind(field_ptr!(g_18.with(|v| v.as_pointer()), __base)),
            2,
            memory_order_seq_cst_4.with(|rc| *rc.borrow()),
        )
    });
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_add_assign(
        LvalueRef::bind(field_ptr!(g_18.with(|v| v.as_pointer()), __base)),
        3,
    );
    let e: Value<i32> = Rc::new(RefCell::new(6));
    let mut ok: bool = ({
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::compare_exchange_strong_8 ( LvalueRef::bind(field_ptr!(field_ptr!(g_18.with(|v| v.as_pointer()) , __base) , __base) ) , LvalueRef ::bind ( e .as_pointer() ) , 9 , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , )
    });
    printf!(
        b"%d %d\n",
        ({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                LvalueRef::bind(field_ptr!(
                    field_ptr!(g_18.with(|v| v.as_pointer()), __base),
                    __base
                )),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        }),
        (ok as i32)
    );
    ok = ({
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::compare_exchange_weak_11 ( LvalueRef::bind(field_ptr!(field_ptr!(g_18.with(|v| v.as_pointer()) , __base) , __base) ) , LvalueRef ::bind ( e .as_pointer() ) , 1 , memory_order_acq_rel_3 .with(|rc| *rc.borrow()) , memory_order_relaxed_0 .with(|rc| *rc.borrow()) , )
    });
    printf!(
        b"%d %d %d\n",
        (ok as i32),
        { (*e.borrow()) },
        (({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::to_i32(
                LvalueRef::bind(field_ptr!(
                    field_ptr!(g_18.with(|v| v.as_pointer()), __base),
                    __base
                )),
            )
        }) as i32)
    );
    printf!(
        b"%d %d %d %d ",
        ({
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ :: operator_post_inc_8 ( LvalueRef::bind(field_ptr!(g_18.with(|v| v.as_pointer()) , __base) ) , 0 , )
        }),
        ({
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_inc_10(
                LvalueRef::bind(field_ptr!(g_18.with(|v| v.as_pointer()), __base)),
            )
        }),
        ({
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ :: operator_post_dec_9 ( LvalueRef::bind(field_ptr!(g_18.with(|v| v.as_pointer()) , __base) ) , 0 , )
        }),
        ({
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_dec_11(
                LvalueRef::bind(field_ptr!(g_18.with(|v| v.as_pointer()), __base)),
            )
        })
    );
    printf!(
        b"%d %d %d\n",
        ({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::exchange(
                LvalueRef::bind(field_ptr!(
                    field_ptr!(g_18.with(|v| v.as_pointer()), __base),
                    __base
                )),
                12,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        }),
        ({
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_or(
                LvalueRef::bind(field_ptr!(g_18.with(|v| v.as_pointer()), __base)),
                3,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        }),
        ({
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_xor(
                LvalueRef::bind(field_ptr!(g_18.with(|v| v.as_pointer()), __base)),
                1,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        })
    );
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_bitand_assign(
        LvalueRef::bind(field_ptr!(g_18.with(|v| v.as_pointer()), __base)),
        6,
    );
    std_atomic_int_::operator_assign_5(LvalueRef::bind(g_18.with(|v| v.as_pointer())), 5);
    let mut k: i32 =
        ({ std_atomic_int_::operator_assign_5(LvalueRef::bind(g_18.with(|v| v.as_pointer())), 7) });
    printf!(
        b"%d %d\n",
        k,
        ({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                LvalueRef::bind(field_ptr!(
                    field_ptr!(g_18.with(|v| v.as_pointer()), __base),
                    __base
                )),
                memory_order_acquire_1.with(|rc| *rc.borrow()),
            )
        })
    );
    printf!(
        b"%d%d ",
        (({
            std_atomic_flag::test_and_set(
                LvalueRef::bind(fl_20.with(|v| v.as_pointer())),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        }) as i32),
        (({
            std_atomic_flag::test_and_set(
                LvalueRef::bind(fl_20.with(|v| v.as_pointer())),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        }) as i32)
    );
    ({
        std_atomic_flag::clear(
            LvalueRef::bind(fl_20.with(|v| v.as_pointer())),
            memory_order_seq_cst_4.with(|rc| *rc.borrow()),
        )
    });
    printf!(
        b"%d\n",
        (({
            std_atomic_flag::test_and_set(
                LvalueRef::bind(fl_20.with(|v| v.as_pointer())),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        }) as i32)
    );
    ({
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::store(
            LvalueRef::bind(field_ptr!(flag_19.with(|v| v.as_pointer()), __base)),
            true,
            memory_order_release_2.with(|rc| *rc.borrow()),
        )
    });
    if ({
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::to_bool(
            LvalueRef::bind(field_ptr!(flag_19.with(|v| v.as_pointer()), __base)),
        )
    }) {
        printf!(
            b"flag %d\n",
            (!({
                std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::to_bool(
                    LvalueRef::bind(field_ptr!(flag_19.with(|v| v.as_pointer()), __base)),
                )
            }) as i32)
        );
    }
    object!(s, S::constructor_1());
    object!(t, (S), |t| {
        std_atomic_int_::constructor_2(field_ptr!(t.clone(), refs), 1);
        std_atomic_bool_::constructor_2(field_ptr!(t.clone(), dirty), false);
        std_atomic_S_ptr_::constructor_2(field_ptr!(t.clone(), next), Ptr::<S>::null());
    });
    std_atomic_S_ptr_::operator_assign_5(
        LvalueRef::bind(field_ptr!(s.as_pointer(), next)),
        (t.as_pointer()),
    );
    ({ S::touch(LvalueRef::bind(s.as_pointer())) });
    printf!(
        b"%d %d %d\n",
        (({
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
                LvalueRef::bind(field_ptr!(field_ptr!(s.as_pointer(), dirty), __base)),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        }) as i32),
        ((({
            std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__::load(
                LvalueRef::bind(field_ptr!(
                    field_ptr!(field_ptr!(s.as_pointer(), next), __base),
                    __base
                )),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        }) == (t.as_pointer())) as i32),
        ({
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_sub(
                LvalueRef::bind(field_ptr!(
                    field_ptr!(
                        ({
                            std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__::load ( LvalueRef::bind(field_ptr!(field_ptr!(field_ptr!(s .as_pointer() , next) , __base) , __base) ) , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , )
                        }),
                        refs
                    ),
                    __base
                )),
                1,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        })
    );
    object!(d, std_atomic_double_::constructor_2(1.5_f64));
    std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__::operator_add_assign(
        LvalueRef::bind(field_ptr!(d.as_pointer(), __base)),
        2_f64,
    );
    let de: Value<f64> = Rc::new(RefCell::new(3.5_f64));
    printf!(
        b"%g %d\n",
        ({
            std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__::fetch_sub(
                LvalueRef::bind(field_ptr!(d.as_pointer(), __base)),
                1_f64,
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        }),
        (({
            std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__::compare_exchange_strong_8 ( LvalueRef::bind(field_ptr!(field_ptr!(d .as_pointer() , __base) , __base) ) , LvalueRef ::bind ( de .as_pointer() ) , 0_f64 , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , )
        }) as i32)
    );
    printf!(b"%g\n", (*de.borrow()));
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    object!(p, std_atomic_int_ptr_::constructor_2(arr.decay()));
    std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ :: operator_post_inc_5 ( LvalueRef::bind(field_ptr!(p .as_pointer() , __base) ) , 0 , ) ;
    std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::operator_inc_7(
        LvalueRef::bind(field_ptr!(p.as_pointer(), __base)),
    );
    printf!( b"%d %d\n" , ( ( { std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::load ( LvalueRef::bind(field_ptr!(field_ptr!(p .as_pointer() , __base) , __base) ) , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , ) } ) .read() ) , ( ( { std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::fetch_sub ( LvalueRef::bind(field_ptr!(p .as_pointer() , __base) ) , 2_isize , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , ) } ) .read() ) );
    printf!( b"%d\n" , ( ( { std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::to_pmuti32 ( LvalueRef::bind(field_ptr!(field_ptr!(p .as_pointer() , __base) , __base) ) , ) } ) .read() ) );
    object!(
        a,
        std_atomic_P_::constructor_2({
            let __v: Value<P> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            P::constructor_1(__v.as_pointer(), 1, 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    );
    object!(q, P::constructor_1(1, 2));
    printf!(
        b"%d ",
        (({
            std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::compare_exchange_strong_8 ( LvalueRef::bind(field_ptr!(a .as_pointer() , __base) ) , LvalueRef ::bind ( q .as_pointer() ) , { let __v: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); P::constructor_1(__v.as_pointer(), 3 , 4 ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , memory_order_seq_cst_4 .with(|rc| *rc.borrow()) , )
        }) as i32)
    );
    let mut r: P = ({
        std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::load(
            LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),
            memory_order_seq_cst_4.with(|rc| *rc.borrow()),
        )
    });
    printf!(b"%d %d ", r.x, r.y);
    ({
        std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::store(
            LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),
            {
                let __v: Value<P> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                P::constructor_1(__v.as_pointer(), 5, 6);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            memory_order_seq_cst_4.with(|rc| *rc.borrow()),
        )
    });
    r = ({
        std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::exchange(
            LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),
            { (*q.borrow()) },
            memory_order_seq_cst_4.with(|rc| *rc.borrow()),
        )
    });
    printf!(b"%d %d\n", r.x, {
        ({
            std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::load(
                LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        })
        .y
    });
    object!(en, std_atomic_E_::constructor_2(E_A));
    std_atomic_E_::operator_assign_5(LvalueRef::bind(en.as_pointer()), E_B);
    printf!(
        b"%d\n",
        ((({
            std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__::to_E(LvalueRef::bind(
                field_ptr!(en.as_pointer(), __base),
            ))
        }) == E_B) as i32)
    );
    ({ atomic_store_14((ul_21.with(|v| v.as_pointer())), 8_u64) });
    ({ atomic_fetch_add_16((ul_21.with(|v| v.as_pointer())), 1_u64) });
    printf!(
        b"%lu %d\n",
        ({ atomic_load_15((ul_21.with(|v| v.as_pointer())),) }),
        (({
            std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__::is_lock_free ( LvalueRef::bind(field_ptr!(field_ptr!(ul_21.with(|v| v.as_pointer()) , __base) , __base) ) , )
        }) as i32)
    );
    ({ atomic_thread_fence_5(memory_order_seq_cst_4.with(|rc| *rc.borrow())) });
    object!(sp, (std_shared_ptr_std_atomic_int__), |sp| {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0 = Rc::new(RefCell::new(3)));
            make_shared_17(sp.clone(), RvalueRef::bind(__tmp_0.as_pointer()))
        })
    });
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_post_dec_9(
        LvalueRef::bind(field_ptr!(
            (({
                std_shared_ptr_std_atomic_int__::operator_deref(LvalueRef::bind(sp.as_pointer()))
            })
            .as_pointer()),
            __base
        )),
        0,
    );
    printf!(
        b"%d\n",
        ({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                LvalueRef::bind(field_ptr!(
                    field_ptr!(
                        ({
                            std_shared_ptr_std_atomic_int__::operator_arrow(LvalueRef::bind(
                                sp.as_pointer(),
                            ))
                        }),
                        __base
                    ),
                    __base
                )),
                memory_order_seq_cst_4.with(|rc| *rc.borrow()),
            )
        })
    );
    const _: () = assert!(true, "std::atomic<int>::is_always_lock_free");;
    printf!(
        b"%d\n",
        ({
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_inc_10(
                LvalueRef::bind(field_ptr!(cnt_22.with(|v| v.as_pointer()), __base)),
            )
        })
    );
    0
}
libcc2rs::shared_static!(
    static cnt_22: Value<std_atomic_int_> = Rc::new(RefCell::new(<std_atomic_int_>::default()));
);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_shared_ptr_std_atomic_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_atomic_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_std_atomic_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_atomic_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = memory_order_relaxed_0.with(|_| ());
    let _ = memory_order_acquire_1.with(|_| ());
    let _ = memory_order_release_2.with(|_| ());
    let _ = memory_order_acq_rel_3.with(|_| ());
    let _ = memory_order_seq_cst_4.with(|_| ());
    let _ = is_always_lock_free_9.with(|_| ());
    let _ = g_18.with(|_| ());
    let _ = flag_19.with(|_| ());
    let _ = fl_20.with(|_| ());
    let _ = ul_21.with(|_| ());
}
