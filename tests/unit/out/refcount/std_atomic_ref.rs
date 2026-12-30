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
thread_local!(
    pub static memory_order_seq_cst_0: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_seq_cst));
);
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_reference_int_::constructor_1(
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
pub struct std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_reference_int_,
}
impl Upcast<std___cpp2rust_atomic_reference_int_>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__>,
    ) -> Ptr<std___cpp2rust_atomic_reference_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__>
    for std___cpp2rust_atomic_reference_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_reference_int_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__>(offset_of_field!(std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__, __base)))
    }
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__ {
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i32 {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load(
            ({
                std___cpp2rust_atomic_reference_int_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
        );
    }
    pub fn store(this: LvalueRef<Self>, mut value: i32, mut _a1: std_memory_order) {
        let this = this.as_pointer();
        ::libcc2rs::atomic_store(
            ({
                std___cpp2rust_atomic_reference_int_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
            value,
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
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__::constructor_2_1(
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
pub struct std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__,
}
impl Upcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__>,
    ) -> Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>(offset_of_field!(std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_reference_int_>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>,
    ) -> Ptr<std___cpp2rust_atomic_reference_int_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>
    for std___cpp2rust_atomic_reference_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_reference_int_>,
    ) -> Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__>(offset_of_field!(std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__, __base)).derived_ptr::<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>(offset_of_field!(std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__, __base)))
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__ {
    pub fn operator_add_assign(this: LvalueRef<Self>, mut n: i32) -> i32 {
        let this = this.as_pointer();
        return {
            let __p = ({
                std___cpp2rust_atomic_reference_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
            let __a = n;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_add(__a)).1
        };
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
#[byte_size(4)]
pub struct std___cpp2rust_atomic_object_int_ {
    #[offset(0)]
    value_: i32,
}
impl std___cpp2rust_atomic_object_int_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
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
    pub fn wait(this: LvalueRef<Const<Self>>, old: i32, mut _a1: std_memory_order) {
        let this = this.const_cast();
        let old: Value<i32> = Rc::new(RefCell::new(old));
        'loop_: while true {
            let value: Value<i32> = Rc::new(RefCell::new(
                ({
                    std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                        LvalueRef::bind(field_ptr!(field_ptr!(this, __base), __base)),
                        memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                    )
                }),
            ));
            if (((value.as_pointer()).to_any()).memcmp(
                &((old.as_pointer()).to_any()),
                (::std::mem::size_of::<i32>()),
            ) != 0)
            {
                return;
            }
            {
                libcc2rs::yield_turn();
                0
            };
        }
    }
    pub fn notify_all(this: LvalueRef<Self>) {
        let this = this.as_pointer();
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_reference_int_ {
    #[offset(0)]
    #[byte_size(8)]
    object_: Ptr<i32>,
}
impl std___cpp2rust_atomic_reference_int_ {
    fn constructor_1(this: Ptr<Self>, object: LvalueRef<i32>) {
        let object = object.as_pointer();
        field!(this, object_).write((object).clone());
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this.with(|__s| __s.object_.clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_atomic_ref_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__,
}
impl Upcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>
    for std_atomic_ref_int_
{
    fn upcast(
        __p: Ptr<std_atomic_ref_int_>,
    ) -> Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_atomic_ref_int_>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>,
    ) -> Ptr<std_atomic_ref_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_atomic_ref_int_>(offset_of_field!(std_atomic_ref_int_, __base))
        })
    }
}
impl Upcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__>
    for std_atomic_ref_int_
{
    fn upcast(
        __p: Ptr<std_atomic_ref_int_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_atomic_ref_int_>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__>,
    ) -> Ptr<std_atomic_ref_int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>(offset_of_field!(std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__, __base)).derived_ptr::<std_atomic_ref_int_>(offset_of_field!(std_atomic_ref_int_, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_reference_int_> for std_atomic_ref_int_ {
    fn upcast(__p: Ptr<std_atomic_ref_int_>) -> Ptr<std___cpp2rust_atomic_reference_int_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std_atomic_ref_int_> for std___cpp2rust_atomic_reference_int_ {
    fn downcast(__p: Ptr<std___cpp2rust_atomic_reference_int_>) -> Ptr<std_atomic_ref_int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__>(offset_of_field!(std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__, __base)).derived_ptr::<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>(offset_of_field!(std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__, __base)).derived_ptr::<std_atomic_ref_int_>(offset_of_field!(std_atomic_ref_int_, __base)))
    }
}
impl std_atomic_ref_int_ {
    pub fn constructor_1(this: Ptr<Self>, object: LvalueRef<i32>) {
        let object = object.as_pointer();
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind((object).clone()),
        );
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
                memory_order_seq_cst_0.with(|rc| *rc.borrow()),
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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(4));
    object!(
        r,
        std_atomic_ref_int_::constructor_1(LvalueRef::bind(x.as_pointer()))
    );
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__::operator_add_assign(
        LvalueRef::bind(field_ptr!(r.as_pointer(), __base)),
        3,
    );
    ({
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__::store(
            LvalueRef::bind(field_ptr!(field_ptr!(r.as_pointer(), __base), __base)),
            (({
                std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__::load(
                    LvalueRef::bind(field_ptr!(field_ptr!(r.as_pointer(), __base), __base)),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                )
            }) * 2),
            memory_order_seq_cst_0.with(|rc| *rc.borrow()),
        )
    });
    printf!(b"%d\n", (*x.borrow()));
    let a: Value<std_atomic_int_> = Rc::new(RefCell::new(<std_atomic_int_>::default()));
    ({
        std_atomic_int_::wait(
            LvalueRef::bind(a.as_pointer()),
            1,
            memory_order_seq_cst_0.with(|rc| *rc.borrow()),
        )
    });
    ({ std_atomic_int_::notify_all(LvalueRef::bind(a.as_pointer())) });
    printf!(
        b"%d\n",
        ({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                LvalueRef::bind(field_ptr!(field_ptr!(a.as_pointer(), __base), __base)),
                memory_order_seq_cst_0.with(|rc| *rc.borrow()),
            )
        })
    );
    let f: Value<std_atomic_flag> = Rc::new(RefCell::new(<std_atomic_flag>::default()));
    ({
        std_atomic_flag::test_and_set(
            LvalueRef::bind(f.as_pointer()),
            memory_order_seq_cst_0.with(|rc| *rc.borrow()),
        )
    });
    ({
        std_atomic_flag::wait(
            LvalueRef::bind(f.as_pointer()),
            false,
            memory_order_seq_cst_0.with(|rc| *rc.borrow()),
        )
    });
    printf!(
        b"%d\n",
        (({
            std_atomic_flag::test(
                LvalueRef::bind(f.as_pointer()),
                memory_order_seq_cst_0.with(|rc| *rc.borrow()),
            )
        }) as i32)
    );
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = memory_order_seq_cst_0.with(|_| ());
}
