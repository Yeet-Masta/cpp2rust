#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
pub static mut memory_order_relaxed_0: std::cell::LazyCell<std_memory_order> =
    std::cell::LazyCell::new(|| unsafe { std_memory_order_relaxed });
pub static mut memory_order_acquire_1: std::cell::LazyCell<std_memory_order> =
    std::cell::LazyCell::new(|| unsafe { std_memory_order_acquire });
pub static mut memory_order_release_2: std::cell::LazyCell<std_memory_order> =
    std::cell::LazyCell::new(|| unsafe { std_memory_order_release });
pub static mut memory_order_acq_rel_3: std::cell::LazyCell<std_memory_order> =
    std::cell::LazyCell::new(|| unsafe { std_memory_order_acq_rel });
pub static mut memory_order_seq_cst_4: std::cell::LazyCell<std_memory_order> =
    std::cell::LazyCell::new(|| unsafe { std_memory_order_seq_cst });
pub unsafe fn atomic_thread_fence_5(mut _a0: std_memory_order) {
    ::libcc2rs::atomic_fence();
}
impl std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<f64>) {
        let value = (value.as_ptr() as *mut f64);
        std___cpp2rust_atomic_object_double_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
    pub __base: std___cpp2rust_atomic_object_double_,
}
impl Upcast<std___cpp2rust_atomic_object_double_>
    for std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__,
    ) -> *mut std___cpp2rust_atomic_object_double_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_double_)
    }
}
impl Downcast<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__>
    for std___cpp2rust_atomic_object_double_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_double_,
    ) -> *mut std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__,
            __base
        )
            as *mut std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__)
    }
}
impl std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> f64 {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__);
        let mut value: f64 = (*std___cpp2rust_atomic_object_double_::__object(LvalueRef::bind(
            &raw const (*this).__base,
        )));
        (&mut value as *mut f64).write(::libcc2rs::atomic_load_unsafe(
            std___cpp2rust_atomic_object_double_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
        ));
        return value;
    }
    pub unsafe fn compare_exchange_strong_8(
        this: LvalueRef<Self>,
        expected: LvalueRef<f64>,
        mut desired: f64,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__);
        let expected = (expected.as_ptr() as *mut f64);
        return ::libcc2rs::atomic_compare_exchange_unsafe(
            std___cpp2rust_atomic_object_double_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            (expected),
            (&mut desired as *mut f64).read(),
        );
    }
}
impl Default for std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
                __base: <std___cpp2rust_atomic_object_double_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<P>) {
        let value = (value.as_ptr() as *mut P);
        std___cpp2rust_atomic_object_P_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    pub __base: std___cpp2rust_atomic_object_P_,
}
impl Upcast<std___cpp2rust_atomic_object_P_>
    for std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__,
    ) -> *mut std___cpp2rust_atomic_object_P_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_P_)
    }
}
impl Downcast<std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__>
    for std___cpp2rust_atomic_object_P_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_P_,
    ) -> *mut std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__,
            __base
        ) as *mut std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__)
    }
}
impl std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> P {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__);
        let mut value: P = (*std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(
            &raw const (*this).__base,
        )));
        (&mut value as *mut P).write(::libcc2rs::atomic_load_unsafe(
            std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(&raw const (*this).__base)),
        ));
        return value;
    }
    pub unsafe fn store(this: LvalueRef<Self>, mut value: P, mut _a1: std_memory_order) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__);
        ::libcc2rs::atomic_store_unsafe(
            std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(&raw const (*this).__base)),
            (&mut value as *mut P).read(),
        );
    }
    pub unsafe fn exchange(this: LvalueRef<Self>, mut value: P, mut _a1: std_memory_order) -> P {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__);
        let mut old: P = value;
        (&mut old as *mut P).write(::libcc2rs::atomic_exchange_unsafe(
            std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(&raw const (*this).__base)),
            (&mut value as *mut P).read(),
        ));
        return old;
    }
    pub unsafe fn compare_exchange_strong_8(
        this: LvalueRef<Self>,
        expected: LvalueRef<P>,
        mut desired: P,
        mut _a2: std_memory_order,
    ) -> bool {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__);
        let expected = (expected.as_ptr() as *mut P);
        return ::libcc2rs::atomic_compare_exchange_unsafe(
            std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(&raw const (*this).__base)),
            (expected),
            (&mut desired as *mut P).read(),
        );
    }
}
impl std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<E>) {
        let value = (value.as_ptr() as *mut E);
        std___cpp2rust_atomic_object_E_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
    pub __base: std___cpp2rust_atomic_object_E_,
}
impl Upcast<std___cpp2rust_atomic_object_E_>
    for std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__,
    ) -> *mut std___cpp2rust_atomic_object_E_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_E_)
    }
}
impl Downcast<std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__>
    for std___cpp2rust_atomic_object_E_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_E_,
    ) -> *mut std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__,
            __base
        ) as *mut std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__)
    }
}
impl std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> E {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__);
        let mut value: E = (*std___cpp2rust_atomic_object_E_::__object(LvalueRef::bind(
            &raw const (*this).__base,
        )));
        (&mut value as *mut E).write(::libcc2rs::atomic_load_unsafe(
            std___cpp2rust_atomic_object_E_::__object(LvalueRef::bind(&raw const (*this).__base)),
        ));
        return value;
    }
    pub unsafe fn to_E(this: LvalueRef<Const<Self>>) -> E {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__);
        return std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__::load(
            LvalueRef::bind(this),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        );
    }
    pub unsafe fn store(this: LvalueRef<Self>, mut value: E, mut _a1: std_memory_order) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__);
        ::libcc2rs::atomic_store_unsafe(
            std___cpp2rust_atomic_object_E_::__object(LvalueRef::bind(&raw const (*this).__base)),
            (&mut value as *mut E).read(),
        );
    }
}
impl Default for std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
                __base: <std___cpp2rust_atomic_object_E_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        std___cpp2rust_atomic_object_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
pub static mut is_always_lock_free_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub __base: std___cpp2rust_atomic_object_int_,
}
impl Upcast<std___cpp2rust_atomic_object_int_>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
    ) -> *mut std___cpp2rust_atomic_object_int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_int_)
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_object_int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_int_,
    ) -> *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
            __base
        ) as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__)
    }
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i32 {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__);
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_int_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__);
        return std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(this),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        );
    }
    pub unsafe fn store(this: LvalueRef<Self>, mut value: i32, mut _a1: std_memory_order) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__);
        ::libcc2rs::atomic_store_unsafe(
            std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(&raw const (*this).__base)),
            value,
        );
    }
    pub unsafe fn exchange(
        this: LvalueRef<Self>,
        mut value: i32,
        mut _a1: std_memory_order,
    ) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__);
        return ::libcc2rs::atomic_exchange_unsafe(
            std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(&raw const (*this).__base)),
            value,
        );
    }
    pub unsafe fn compare_exchange_strong_8(
        this: LvalueRef<Self>,
        expected: LvalueRef<i32>,
        mut desired: i32,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__);
        let expected = (expected.as_ptr() as *mut i32);
        return ::libcc2rs::atomic_compare_exchange_unsafe(
            std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(&raw const (*this).__base)),
            (expected),
            desired,
        );
    }
    pub unsafe fn compare_exchange_weak_11(
        this: LvalueRef<Self>,
        expected: LvalueRef<i32>,
        mut desired: i32,
        mut _a2: std_memory_order,
        mut _a3: std_memory_order,
    ) -> bool {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__);
        let expected = (expected.as_ptr() as *mut i32);
        return std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::compare_exchange_strong_8 ( LvalueRef::bind(this ) , LvalueRef ::bind ( expected ) , desired , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) ;
    }
}
impl Default for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
                __base: <std___cpp2rust_atomic_object_int_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<bool>) {
        let value = (value.as_ptr() as *mut bool);
        std___cpp2rust_atomic_object_bool_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub __base: std___cpp2rust_atomic_object_bool_,
}
impl Upcast<std___cpp2rust_atomic_object_bool_>
    for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
    ) -> *mut std___cpp2rust_atomic_object_bool_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_bool_)
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>
    for std___cpp2rust_atomic_object_bool_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_bool_,
    ) -> *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
            __base
        ) as *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__)
    }
}
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__);
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_bool_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__);
        return std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
            LvalueRef::bind(this),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        );
    }
    pub unsafe fn store(this: LvalueRef<Self>, mut value: bool, mut _a1: std_memory_order) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__);
        ::libcc2rs::atomic_store_unsafe(
            std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            value,
        );
    }
}
impl Default for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
                __base: <std___cpp2rust_atomic_object_bool_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<u64>) {
        let value = (value.as_ptr() as *mut u64);
        std___cpp2rust_atomic_object_unsigned_long_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    pub __base: std___cpp2rust_atomic_object_unsigned_long_,
}
impl Upcast<std___cpp2rust_atomic_object_unsigned_long_>
    for std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    ) -> *mut std___cpp2rust_atomic_object_unsigned_long_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_unsigned_long_)
    }
}
impl
    Downcast<
        std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    > for std___cpp2rust_atomic_object_unsigned_long_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_unsigned_long_,
    ) -> *mut std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
    {
        (derived_ptr!(__p, std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__, __base) as *mut std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ )
    }
}
impl std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn is_lock_free(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ );
        return true;
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> u64 {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ );
        return ::libcc2rs::atomic_load_unsafe(
            std___cpp2rust_atomic_object_unsigned_long_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
        );
    }
    pub unsafe fn store(this: LvalueRef<Self>, mut value: u64, mut _a1: std_memory_order) {
        let this = (this.as_ptr() as *mut std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ );
        ::libcc2rs::atomic_store_unsafe(
            std___cpp2rust_atomic_object_unsigned_long_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            value,
        );
    }
}
impl Default
    for std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ { __base : <std___cpp2rust_atomic_object_unsigned_long_ >::default() , }
        }
    }
}
impl std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<*mut S>) {
        let value = (value.as_ptr() as *mut *mut S);
        std___cpp2rust_atomic_object_S_ptr_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    pub __base: std___cpp2rust_atomic_object_S_ptr_,
}
impl Upcast<std___cpp2rust_atomic_object_S_ptr_>
    for std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
    ) -> *mut std___cpp2rust_atomic_object_S_ptr_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_S_ptr_)
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__>
    for std___cpp2rust_atomic_object_S_ptr_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_S_ptr_,
    ) -> *mut std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
            __base
        ) as *mut std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__)
    }
}
impl std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> *mut S {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__);
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_S_ptr_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn store(this: LvalueRef<Self>, mut value: *mut S, mut _a1: std_memory_order) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__);
        ::libcc2rs::atomic_store_unsafe(
            std___cpp2rust_atomic_object_S_ptr_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            value,
        );
    }
}
impl Default for std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
                __base: <std___cpp2rust_atomic_object_S_ptr_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<*mut i32>) {
        let value = (value.as_ptr() as *mut *mut i32);
        std___cpp2rust_atomic_object_int_ptr_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub __base: std___cpp2rust_atomic_object_int_ptr_,
}
impl Upcast<std___cpp2rust_atomic_object_int_ptr_>
    for std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
    ) -> *mut std___cpp2rust_atomic_object_int_ptr_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_int_ptr_)
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__>
    for std___cpp2rust_atomic_object_int_ptr_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_int_ptr_,
    ) -> *mut std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
            __base
        )
            as *mut std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__)
    }
}
impl std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> *mut i32 {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__);
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_int_ptr_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn to_pmuti32(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__);
        return std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::load(
            LvalueRef::bind(this),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        );
    }
    pub unsafe fn compare_exchange_strong_8(
        this: LvalueRef<Self>,
        expected: LvalueRef<*mut i32>,
        mut desired: *mut i32,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__);
        let expected = (expected.as_ptr() as *mut *mut i32);
        return ::libcc2rs::atomic_compare_exchange_unsafe(
            std___cpp2rust_atomic_object_int_ptr_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            (expected),
            desired,
        );
    }
}
impl Default for std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
                __base: <std___cpp2rust_atomic_object_int_ptr_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub __base: std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
}
impl Upcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
    ) -> *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__)
    }
}
impl Downcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
    ) -> *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
            __base
        ) as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__)
    }
}
impl Upcast<std___cpp2rust_atomic_object_int_>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
    ) -> *mut std___cpp2rust_atomic_object_int_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_int_)
    }
}
impl Downcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_object_int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_int_,
    ) -> *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
            __base.__base
        ) as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__)
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn fetch_add(this: LvalueRef<Self>, mut n: i32, mut _a1: std_memory_order) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__);
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).0
        };
    }
    pub unsafe fn fetch_sub(this: LvalueRef<Self>, mut n: i32, mut _a1: std_memory_order) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__);
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_sub(__a)).0
        };
    }
    pub unsafe fn fetch_or(this: LvalueRef<Self>, mut n: i32, mut _a1: std_memory_order) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__);
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v | __a).0
        };
    }
    pub unsafe fn fetch_xor(this: LvalueRef<Self>, mut n: i32, mut _a1: std_memory_order) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__);
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v ^ __a).0
        };
    }
    pub unsafe fn operator_post_inc_8(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__);
        return std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_add(
            LvalueRef::bind(this),
            1,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        );
    }
    pub unsafe fn operator_post_dec_9(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__);
        return std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_sub(
            LvalueRef::bind(this),
            1,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        );
    }
    pub unsafe fn operator_inc_10(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__);
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = 1;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).1
        };
    }
    pub unsafe fn operator_dec_11(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__);
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = 1;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_sub(__a)).1
        };
    }
    pub unsafe fn operator_add_assign(this: LvalueRef<Self>, mut n: i32) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__);
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).1
        };
    }
    pub unsafe fn operator_bitand_assign(this: LvalueRef<Self>, mut n: i32) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__);
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v & __a).1
        };
    }
}
impl Default for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
                __base:
                    <std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>::default(
                    ),
            }
        }
    }
}
impl std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<u64>) {
        let value = (value.as_ptr() as *mut u64);
        std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(value )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    pub __base:
        std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
}
impl
    Upcast<std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>
    for std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    ) -> *mut std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
    {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ )
    }
}
impl
    Downcast<
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    > for std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ ) -> *mut std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__{
        (derived_ptr!(__p, std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__, __base) as *mut std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ )
    }
}
impl Upcast<std___cpp2rust_atomic_object_unsigned_long_>
    for std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    ) -> *mut std___cpp2rust_atomic_object_unsigned_long_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_unsigned_long_)
    }
}
impl
    Downcast<
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    > for std___cpp2rust_atomic_object_unsigned_long_
{
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_unsigned_long_ ) -> *mut std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__{
        (derived_ptr!(__p, std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__, __base.__base) as *mut std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ )
    }
}
impl std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn fetch_add(this: LvalueRef<Self>, mut n: u64, mut _a1: std_memory_order) -> u64 {
        let this = (this.as_ptr() as *mut std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ );
        return {
            let __p = std___cpp2rust_atomic_object_unsigned_long_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: u64| __v.wrapping_add(__a)).0
        };
    }
}
impl Default
    for std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ { __base : <std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ >::default() , }
        }
    }
}
impl std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<*mut S>) {
        let value = (value.as_ptr() as *mut *mut S);
        std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    pub __base: std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
}
impl Upcast<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__>
    for std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
    ) -> *mut std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__)
    }
}
impl Downcast<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>
    for std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
    ) -> *mut std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
            __base
        )
            as *mut std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__)
    }
}
impl Upcast<std___cpp2rust_atomic_object_S_ptr_>
    for std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
    ) -> *mut std___cpp2rust_atomic_object_S_ptr_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_S_ptr_)
    }
}
impl Downcast<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>
    for std___cpp2rust_atomic_object_S_ptr_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_S_ptr_,
    ) -> *mut std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
            __base.__base
        )
            as *mut std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__)
    }
}
impl std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ { __base : <std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ >::default() , }
        }
    }
}
impl std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<*mut i32>) {
        let value = (value.as_ptr() as *mut *mut i32);
        std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(value )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub __base: std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
}
impl Upcast<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__>
    for std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
    ) -> *mut std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__)
    }
}
impl Downcast<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>
    for std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
    ) -> *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
            __base
        )
            as *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__)
    }
}
impl Upcast<std___cpp2rust_atomic_object_int_ptr_>
    for std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
    ) -> *mut std___cpp2rust_atomic_object_int_ptr_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_int_ptr_)
    }
}
impl Downcast<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>
    for std___cpp2rust_atomic_object_int_ptr_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_int_ptr_,
    ) -> *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
            __base.__base
        )
            as *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__)
    }
}
impl std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn fetch_add(
        this: LvalueRef<Self>,
        mut n: isize,
        mut _a1: std_memory_order,
    ) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__);
        let mut value: *mut i32 =
            std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::load(
                LvalueRef::bind(&raw const (*this).__base),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
            );
        'loop_: while !({
            let _expected: *mut *mut i32 = &mut value;
            let _desired: *mut i32 = value.offset((n) as isize);
            std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::compare_exchange_strong_8 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( _expected ) , _desired , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , )
        }) {}
        return value;
    }
    pub unsafe fn fetch_sub(
        this: LvalueRef<Self>,
        mut n: isize,
        mut _a1: std_memory_order,
    ) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__);
        return std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::fetch_add ( LvalueRef::bind(this ) , - n , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) ;
    }
    pub unsafe fn operator_post_inc_5(this: LvalueRef<Self>, mut _a0: i32) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__);
        return std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::fetch_add ( LvalueRef::bind(this ) , 1_isize , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) ;
    }
    pub unsafe fn operator_inc_7(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__);
        return std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::fetch_add ( LvalueRef::bind(this ) , 1_isize , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) . offset ( ( 1 ) as isize ) ;
    }
}
impl Default for std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ { __base : <std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ >::default() , }
        }
    }
}
impl std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<f64>) {
        let value = (value.as_ptr() as *mut f64);
        std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ {
    pub __base: std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__,
}
impl Upcast<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__>
    for std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__,
    ) -> *mut std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__)
    }
}
impl Downcast<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>
    for std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__,
    ) -> *mut std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__,
            __base
        )
            as *mut std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__)
    }
}
impl Upcast<std___cpp2rust_atomic_object_double_>
    for std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__,
    ) -> *mut std___cpp2rust_atomic_object_double_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_double_)
    }
}
impl Downcast<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>
    for std___cpp2rust_atomic_object_double_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_double_,
    ) -> *mut std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__,
            __base.__base
        )
            as *mut std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__)
    }
}
impl std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn fetch_add(this: LvalueRef<Self>, mut n: f64, mut _a1: std_memory_order) -> f64 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__);
        let mut value: f64 =
            std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__::load(
                LvalueRef::bind(&raw const (*this).__base),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
            );
        'loop_: while !({
            let _expected: *mut f64 = &mut value;
            let _desired: f64 = ((value) + (n));
            std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__::compare_exchange_strong_8 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( _expected ) , _desired , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , )
        }) {}
        return value;
    }
    pub unsafe fn fetch_sub(this: LvalueRef<Self>, mut n: f64, mut _a1: std_memory_order) -> f64 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__);
        return std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__::fetch_add ( LvalueRef::bind(this ) , - n , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) ;
    }
    pub unsafe fn operator_add_assign(this: LvalueRef<Self>, mut n: f64) -> f64 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__);
        return ( ( std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__::fetch_add ( LvalueRef::bind(this ) , n , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) ) + ( n ) ) ;
    }
}
impl Default for std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ { __base : <std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_int_ {
    value_: i32,
}
impl std___cpp2rust_atomic_object_int_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_int_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut i32);
    }
}
impl Default for std___cpp2rust_atomic_object_int_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_int_ { value_: 0_i32 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_bool_ {
    value_: bool,
}
impl std___cpp2rust_atomic_object_bool_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<bool>) {
        let value = (value.as_ptr() as *mut bool);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut bool {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_bool_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut bool);
    }
}
impl Default for std___cpp2rust_atomic_object_bool_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_bool_ { value_: false } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_unsigned_long_ {
    value_: u64,
}
impl std___cpp2rust_atomic_object_unsigned_long_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<u64>) {
        let value = (value.as_ptr() as *mut u64);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut u64 {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_unsigned_long_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut u64);
    }
}
impl Default for std___cpp2rust_atomic_object_unsigned_long_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_unsigned_long_ { value_: 0_u64 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_S_ptr_ {
    value_: *mut S,
}
impl std___cpp2rust_atomic_object_S_ptr_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<*mut S>) {
        let value = (value.as_ptr() as *mut *mut S);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut *mut S {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_S_ptr_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut *mut S);
    }
}
impl Default for std___cpp2rust_atomic_object_S_ptr_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_object_S_ptr_ {
                value_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_double_ {
    value_: f64,
}
impl std___cpp2rust_atomic_object_double_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<f64>) {
        let value = (value.as_ptr() as *mut f64);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut f64 {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_double_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut f64);
    }
}
impl Default for std___cpp2rust_atomic_object_double_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_double_ { value_: 0_f64 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_int_ptr_ {
    value_: *mut i32,
}
impl std___cpp2rust_atomic_object_int_ptr_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<*mut i32>) {
        let value = (value.as_ptr() as *mut *mut i32);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut *mut i32 {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_int_ptr_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut *mut i32);
    }
}
impl Default for std___cpp2rust_atomic_object_int_ptr_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_object_int_ptr_ {
                value_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_P_ {
    value_: P,
}
impl std___cpp2rust_atomic_object_P_ {
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<P>) {
        let value = (value.as_ptr() as *mut P);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut P {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_P_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut P);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_E_ {
    value_: E,
}
impl std___cpp2rust_atomic_object_E_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<E>) {
        let value = (value.as_ptr() as *mut E);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut E {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_E_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut E);
    }
}
impl Default for std___cpp2rust_atomic_object_E_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_E_ { value_: 0_i32 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_bool_ {
    pub __base: std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
}
impl Upcast<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>
    for std_atomic_bool_
{
    unsafe fn upcast(
        __p: *mut std_atomic_bool_,
    ) -> *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__)
    }
}
impl Downcast<std_atomic_bool_>
    for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
    ) -> *mut std_atomic_bool_ {
        (derived_ptr!(__p, std_atomic_bool_, __base) as *mut std_atomic_bool_)
    }
}
impl Upcast<std___cpp2rust_atomic_object_bool_> for std_atomic_bool_ {
    unsafe fn upcast(__p: *mut std_atomic_bool_) -> *mut std___cpp2rust_atomic_object_bool_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_bool_)
    }
}
impl Downcast<std_atomic_bool_> for std___cpp2rust_atomic_object_bool_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_bool_) -> *mut std_atomic_bool_ {
        (derived_ptr!(__p, std_atomic_bool_, __base.__base) as *mut std_atomic_bool_)
    }
}
impl std_atomic_bool_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: bool) {
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
    pub unsafe fn operator_assign_5(this: LvalueRef<Self>, mut value: bool) -> bool {
        let this = (this.as_ptr() as *mut std_atomic_bool_);
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::store(
            LvalueRef::bind(&raw mut (*this).__base),
            value,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        );
        return value;
    }
}
impl Default for std_atomic_bool_ {
    fn default() -> Self {
        unsafe {
            std_atomic_bool_ { __base : <std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_int_ {
    pub __base: std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
}
impl Upcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>
    for std_atomic_int_
{
    unsafe fn upcast(
        __p: *mut std_atomic_int_,
    ) -> *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__)
    }
}
impl Downcast<std_atomic_int_>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
    ) -> *mut std_atomic_int_ {
        (derived_ptr!(__p, std_atomic_int_, __base) as *mut std_atomic_int_)
    }
}
impl Upcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>
    for std_atomic_int_
{
    unsafe fn upcast(
        __p: *mut std_atomic_int_,
    ) -> *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
        (base_ptr!(__p, __base.__base)
            as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__)
    }
}
impl Downcast<std_atomic_int_>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
    ) -> *mut std_atomic_int_ {
        (derived_ptr!(__p, std_atomic_int_, __base.__base) as *mut std_atomic_int_)
    }
}
impl Upcast<std___cpp2rust_atomic_object_int_> for std_atomic_int_ {
    unsafe fn upcast(__p: *mut std_atomic_int_) -> *mut std___cpp2rust_atomic_object_int_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_atomic_object_int_)
    }
}
impl Downcast<std_atomic_int_> for std___cpp2rust_atomic_object_int_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_int_) -> *mut std_atomic_int_ {
        (derived_ptr!(__p, std_atomic_int_, __base.__base.__base) as *mut std_atomic_int_)
    }
}
impl std_atomic_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: i32) {
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
    pub unsafe fn operator_assign_5(this: LvalueRef<Self>, mut value: i32) -> i32 {
        let this = (this.as_ptr() as *mut std_atomic_int_);
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::store(
            LvalueRef::bind(&raw mut (*this).__base.__base),
            value,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        );
        return value;
    }
}
impl Default for std_atomic_int_ {
    fn default() -> Self {
        unsafe {
            std_atomic_int_ {
                __base:
                    <std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>::default(
                    ),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_unsigned_long_ {
    pub __base:
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
}
impl
    Upcast<
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    > for std_atomic_unsigned_long_
{
    unsafe fn upcast(__p: *mut std_atomic_unsigned_long_ ) -> *mut std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__{
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ )
    }
}
impl Downcast<std_atomic_unsigned_long_>
    for std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    ) -> *mut std_atomic_unsigned_long_ {
        (derived_ptr!(__p, std_atomic_unsigned_long_, __base) as *mut std_atomic_unsigned_long_)
    }
}
impl
    Upcast<std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__>
    for std_atomic_unsigned_long_
{
    unsafe fn upcast(
        __p: *mut std_atomic_unsigned_long_,
    ) -> *mut std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
    {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ )
    }
}
impl Downcast<std_atomic_unsigned_long_>
    for std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__,
    ) -> *mut std_atomic_unsigned_long_ {
        (derived_ptr!(__p, std_atomic_unsigned_long_, __base.__base)
            as *mut std_atomic_unsigned_long_)
    }
}
impl Upcast<std___cpp2rust_atomic_object_unsigned_long_> for std_atomic_unsigned_long_ {
    unsafe fn upcast(
        __p: *mut std_atomic_unsigned_long_,
    ) -> *mut std___cpp2rust_atomic_object_unsigned_long_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_atomic_object_unsigned_long_)
    }
}
impl Downcast<std_atomic_unsigned_long_> for std___cpp2rust_atomic_object_unsigned_long_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_unsigned_long_,
    ) -> *mut std_atomic_unsigned_long_ {
        (derived_ptr!(__p, std_atomic_unsigned_long_, __base.__base.__base)
            as *mut std_atomic_unsigned_long_)
    }
}
impl std_atomic_unsigned_long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(& mut value )) ;
    }
}
impl Default for std_atomic_unsigned_long_ {
    fn default() -> Self {
        unsafe {
            std_atomic_unsigned_long_ { __base : <std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_S_ptr_ {
    pub __base: std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
}
impl Upcast<std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__>
    for std_atomic_S_ptr_
{
    unsafe fn upcast(
        __p: *mut std_atomic_S_ptr_,
    ) -> *mut std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__)
    }
}
impl Downcast<std_atomic_S_ptr_>
    for std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
    ) -> *mut std_atomic_S_ptr_ {
        (derived_ptr!(__p, std_atomic_S_ptr_, __base) as *mut std_atomic_S_ptr_)
    }
}
impl Upcast<std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__>
    for std_atomic_S_ptr_
{
    unsafe fn upcast(
        __p: *mut std_atomic_S_ptr_,
    ) -> *mut std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__ {
        (base_ptr!(__p, __base.__base)
            as *mut std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__)
    }
}
impl Downcast<std_atomic_S_ptr_>
    for std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__,
    ) -> *mut std_atomic_S_ptr_ {
        (derived_ptr!(__p, std_atomic_S_ptr_, __base.__base) as *mut std_atomic_S_ptr_)
    }
}
impl Upcast<std___cpp2rust_atomic_object_S_ptr_> for std_atomic_S_ptr_ {
    unsafe fn upcast(__p: *mut std_atomic_S_ptr_) -> *mut std___cpp2rust_atomic_object_S_ptr_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_atomic_object_S_ptr_)
    }
}
impl Downcast<std_atomic_S_ptr_> for std___cpp2rust_atomic_object_S_ptr_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_S_ptr_) -> *mut std_atomic_S_ptr_ {
        (derived_ptr!(__p, std_atomic_S_ptr_, __base.__base.__base) as *mut std_atomic_S_ptr_)
    }
}
impl std_atomic_S_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: *mut S) {
        std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
    pub unsafe fn operator_assign_5(this: LvalueRef<Self>, mut value: *mut S) -> *mut S {
        let this = (this.as_ptr() as *mut std_atomic_S_ptr_);
        std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__::store(
            LvalueRef::bind(&raw mut (*this).__base.__base),
            value,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        );
        return value;
    }
}
impl Default for std_atomic_S_ptr_ {
    fn default() -> Self {
        unsafe {
            std_atomic_S_ptr_ { __base : <std___cpp2rust_atomic_pointer_S_ptr__std___cpp2rust_atomic_object_S_ptr__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_double_ {
    pub __base: std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__,
}
impl Upcast<std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__>
    for std_atomic_double_
{
    unsafe fn upcast(
        __p: *mut std_atomic_double_,
    ) -> *mut std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__)
    }
}
impl Downcast<std_atomic_double_>
    for std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__,
    ) -> *mut std_atomic_double_ {
        (derived_ptr!(__p, std_atomic_double_, __base) as *mut std_atomic_double_)
    }
}
impl Upcast<std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__>
    for std_atomic_double_
{
    unsafe fn upcast(
        __p: *mut std_atomic_double_,
    ) -> *mut std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__ {
        (base_ptr!(__p, __base.__base)
            as *mut std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__)
    }
}
impl Downcast<std_atomic_double_>
    for std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__,
    ) -> *mut std_atomic_double_ {
        (derived_ptr!(__p, std_atomic_double_, __base.__base) as *mut std_atomic_double_)
    }
}
impl Upcast<std___cpp2rust_atomic_object_double_> for std_atomic_double_ {
    unsafe fn upcast(__p: *mut std_atomic_double_) -> *mut std___cpp2rust_atomic_object_double_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_atomic_object_double_)
    }
}
impl Downcast<std_atomic_double_> for std___cpp2rust_atomic_object_double_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_double_) -> *mut std_atomic_double_ {
        (derived_ptr!(__p, std_atomic_double_, __base.__base.__base) as *mut std_atomic_double_)
    }
}
impl std_atomic_double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: f64) {
        std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
}
impl Default for std_atomic_double_ {
    fn default() -> Self {
        unsafe {
            std_atomic_double_ { __base : <std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_int_ptr_ {
    pub __base: std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
}
impl Upcast<std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__>
    for std_atomic_int_ptr_
{
    unsafe fn upcast(
        __p: *mut std_atomic_int_ptr_,
    ) -> *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__)
    }
}
impl Downcast<std_atomic_int_ptr_>
    for std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
    ) -> *mut std_atomic_int_ptr_ {
        (derived_ptr!(__p, std_atomic_int_ptr_, __base) as *mut std_atomic_int_ptr_)
    }
}
impl Upcast<std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__>
    for std_atomic_int_ptr_
{
    unsafe fn upcast(
        __p: *mut std_atomic_int_ptr_,
    ) -> *mut std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
        (base_ptr!(__p, __base.__base)
            as *mut std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__)
    }
}
impl Downcast<std_atomic_int_ptr_>
    for std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
    ) -> *mut std_atomic_int_ptr_ {
        (derived_ptr!(__p, std_atomic_int_ptr_, __base.__base) as *mut std_atomic_int_ptr_)
    }
}
impl Upcast<std___cpp2rust_atomic_object_int_ptr_> for std_atomic_int_ptr_ {
    unsafe fn upcast(__p: *mut std_atomic_int_ptr_) -> *mut std___cpp2rust_atomic_object_int_ptr_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_atomic_object_int_ptr_)
    }
}
impl Downcast<std_atomic_int_ptr_> for std___cpp2rust_atomic_object_int_ptr_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_int_ptr_,
    ) -> *mut std_atomic_int_ptr_ {
        (derived_ptr!(__p, std_atomic_int_ptr_, __base.__base.__base) as *mut std_atomic_int_ptr_)
    }
}
impl std_atomic_int_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: *mut i32) {
        std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(& mut value )) ;
    }
}
impl Default for std_atomic_int_ptr_ {
    fn default() -> Self {
        unsafe {
            std_atomic_int_ptr_ { __base : <std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_P_ {
    pub __base: std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__,
}
impl Upcast<std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__> for std_atomic_P_ {
    unsafe fn upcast(
        __p: *mut std_atomic_P_,
    ) -> *mut std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__)
    }
}
impl Downcast<std_atomic_P_> for std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__,
    ) -> *mut std_atomic_P_ {
        (derived_ptr!(__p, std_atomic_P_, __base) as *mut std_atomic_P_)
    }
}
impl Upcast<std___cpp2rust_atomic_object_P_> for std_atomic_P_ {
    unsafe fn upcast(__p: *mut std_atomic_P_) -> *mut std___cpp2rust_atomic_object_P_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_P_)
    }
}
impl Downcast<std_atomic_P_> for std___cpp2rust_atomic_object_P_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_P_) -> *mut std_atomic_P_ {
        (derived_ptr!(__p, std_atomic_P_, __base.__base) as *mut std_atomic_P_)
    }
}
impl std_atomic_P_ {
    pub unsafe fn constructor_2(this: *mut Self, mut value: P) {
        std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_E_ {
    pub __base: std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__,
}
impl Upcast<std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__> for std_atomic_E_ {
    unsafe fn upcast(
        __p: *mut std_atomic_E_,
    ) -> *mut std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__)
    }
}
impl Downcast<std_atomic_E_> for std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__,
    ) -> *mut std_atomic_E_ {
        (derived_ptr!(__p, std_atomic_E_, __base) as *mut std_atomic_E_)
    }
}
impl Upcast<std___cpp2rust_atomic_object_E_> for std_atomic_E_ {
    unsafe fn upcast(__p: *mut std_atomic_E_) -> *mut std___cpp2rust_atomic_object_E_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_E_)
    }
}
impl Downcast<std_atomic_E_> for std___cpp2rust_atomic_object_E_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_E_) -> *mut std_atomic_E_ {
        (derived_ptr!(__p, std_atomic_E_, __base.__base) as *mut std_atomic_E_)
    }
}
impl std_atomic_E_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: E) {
        std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
    pub unsafe fn operator_assign_5(this: LvalueRef<Self>, mut value: E) -> E {
        let this = (this.as_ptr() as *mut std_atomic_E_);
        std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__::store(
            LvalueRef::bind(&raw mut (*this).__base),
            value,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        );
        return value;
    }
}
impl Default for std_atomic_E_ {
    fn default() -> Self {
        unsafe {
            std_atomic_E_ {
                __base: <std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__>::default(
                ),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_flag {
    value_: bool,
}
impl std_atomic_flag {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).value_).write(false);
    }
    pub unsafe fn test_and_set(this: LvalueRef<Self>, mut _a0: std_memory_order) -> bool {
        let this = (this.as_ptr() as *mut std_atomic_flag);
        return ::libcc2rs::atomic_exchange_unsafe((&mut (*this).value_ as *mut bool), true);
    }
    pub unsafe fn clear(this: LvalueRef<Self>, mut _a0: std_memory_order) {
        let this = (this.as_ptr() as *mut std_atomic_flag);
        ::libcc2rs::atomic_store_unsafe((&mut (*this).value_ as *mut bool), false);
    }
    pub unsafe fn test(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = (this.as_ptr() as *const std_atomic_flag);
        return ::libcc2rs::atomic_load_unsafe(
            ((&(*this).value_ as *const bool) as *const bool).cast_mut(),
        );
    }
    pub unsafe fn wait(this: LvalueRef<Const<Self>>, mut old: bool, mut _a1: std_memory_order) {
        let this = (this.as_ptr() as *const std_atomic_flag);
        'loop_: while ((std_atomic_flag::test(
            LvalueRef::bind(this),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        ) as i32)
            == (old as i32))
        {
            libc::sched_yield();
        }
    }
    pub unsafe fn notify_one(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_atomic_flag);
    }
    pub unsafe fn notify_all(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_atomic_flag);
    }
}
impl Default for std_atomic_flag {
    fn default() -> Self {
        unsafe { std_atomic_flag { value_: false } }
    }
}
pub unsafe fn atomic_store_14(mut a: *mut std_atomic_unsigned_long_, mut value: u64) {
    std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__::store(
        LvalueRef::bind(&raw mut (*a).__base.__base),
        value,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
    );
}
pub unsafe fn atomic_load_15(mut a: *const std_atomic_unsigned_long_) -> u64 {
    return std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__::load ( LvalueRef::bind(&raw const ( * a ) . __base . __base ) , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) ;
}
pub unsafe fn atomic_fetch_add_16(mut a: *mut std_atomic_unsigned_long_, mut n: u64) -> u64 {
    return std___cpp2rust_atomic_integer_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__::fetch_add ( LvalueRef::bind(&raw mut ( * a ) . __base ) , n , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_type_info);
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_type_info);
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while (((*c) as i32) != (0)) {
                'for_body: {
                    hash = ((((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0));
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
    }
}
impl std_shared_ptr_std_atomic_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std_atomic_int_) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(
            std_shared_ptr_std_atomic_int__::__new_block_40_struct_std_atomic_int_(p, FalseType),
        );
        std_shared_ptr_std_atomic_int__::__share_this_44_struct_std_atomic_int_(
            LvalueRef::bind(this),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_atomic_int__ {
    pointer_: *mut std_atomic_int_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_atomic_int__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<std_atomic_int_> {
        let this = (this.as_ptr() as *const std_shared_ptr_std_atomic_int__);
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut std_atomic_int_ {
        let this = (this.as_ptr() as *const std_shared_ptr_std_atomic_int__);
        return (*this).pointer_;
    }
    unsafe fn __new_block_40_struct_std_atomic_int_(
        mut p: *mut std_atomic_int_,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std_atomic_int_>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std_atomic_int__ = Box::leak(Box::new(
                            <std___pointer_block_std_atomic_int__>::zero_init(),
                        ));
                        std___pointer_block_std_atomic_int__::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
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
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_struct_std_atomic_int__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std_atomic_int_,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_atomic_int__);
    }
    unsafe fn __share_this_44_struct_std_atomic_int_(
        this: LvalueRef<Self>,
        mut p: *mut std_atomic_int_,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_atomic_int__);
        std_shared_ptr_std_atomic_int__::__share_43_struct_std_atomic_int__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_atomic_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_atomic_int__);
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___control_block {
    pub __vptr: VPtr<std___control_block_VTable>,
    pub uses: i64,
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___control_block, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___control_block),
    pub __destroy: unsafe fn(*mut std___control_block),
    pub dispose: unsafe fn(LvalueRef<std___control_block>),
    pub deleter: unsafe fn(
        LvalueRef<std___control_block>,
        LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .dispose;
        __f(this)
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .deleter;
        __f(this, __a0)
    }
}
impl Polymorphic for std___control_block {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___control_block) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = (this.as_ptr() as *mut std___control_block);
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write(1_i64);
        (&raw mut (*this).weak_uses).write(1_i64);
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std___control_block);
        let _a0 = (_a0.as_ptr() as *const std_type_info);
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) + (1_i64));
        }
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) - (1_i64));
            if (((*block).uses) == (0_i64)) {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) + (1_i64));
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) - (1_i64));
            if (((*block).weak_uses) == (0_i64)) {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = (__p as *mut std___control_block);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = (_a0.as_ptr() as *const std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std_atomic_int__ {
    pub __base: std___control_block,
    pointer_: *mut std_atomic_int_,
}
impl std___pointer_block_std_atomic_int__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_atomic_int__>(
            c"St15__pointer_blockISt6atomicIiEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_atomic_int__, __base)
                as *mut std___pointer_block_std_atomic_int__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_atomic_int__>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_atomic_int__, __base)
                as *mut std___pointer_block_std_atomic_int__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_atomic_int__, __base)
                as *mut std___pointer_block_std_atomic_int__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_atomic_int__::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_std_atomic_int__,
                    __base
                ) as *mut std___pointer_block_std_atomic_int__),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std_atomic_int__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___pointer_block_std_atomic_int__),
                __base
            ) as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_atomic_int__ {
    unsafe fn upcast(__p: *mut std___pointer_block_std_atomic_int__) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_std_atomic_int__> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___pointer_block_std_atomic_int__ {
        (derived_ptr!(__p, std___pointer_block_std_atomic_int__, __base)
            as *mut std___pointer_block_std_atomic_int__)
    }
}
impl Polymorphic for std___pointer_block_std_atomic_int__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___pointer_block_std_atomic_int__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_std_atomic_int__ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std_atomic_int__) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_atomic_int__ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std_atomic_int__>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_std_atomic_int__);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_atomic_int__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std_atomic_int_) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_std_atomic_int__::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_std_atomic_int__);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_atomic_int__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_std_atomic_int__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_std_atomic_int__::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_atomic_int__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std_atomic_int__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_std_atomic_int__::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_std_atomic_int__ {}
pub unsafe fn make_shared_17(__return: *mut std_shared_ptr_std_atomic_int__, args: RvalueRef<i32>) {
    let args = (args.as_ptr() as *mut i32);
    let mut p: *mut std_atomic_int_ = {
        let __p: *mut std_atomic_int_ = Box::leak(Box::new(<std_atomic_int_>::zero_init()));
        std_atomic_int_::constructor_2(__p, (*args));
        __p
    };
    std_shared_ptr_std_atomic_int__::constructor_3_1(__return, p);
    return;
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct P {
    pub x: i32,
    pub y: i32,
}
impl P {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32, mut b: i32) {
        (&raw mut (*this).x).write(a);
        (&raw mut (*this).y).write(b);
    }
}
pub type E = i32;
pub const E_A: E = 0;
pub const E_B: E = 1;
pub static mut g_18: std::cell::LazyCell<std_atomic_int_> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_atomic_int_ = ZeroInitialization::zero_init();
        std_atomic_int_::constructor_2(&raw mut __v, 1);
        __v
    }
});
pub static mut flag_19: std::cell::LazyCell<std_atomic_bool_> =
    std::cell::LazyCell::new(|| unsafe { <std_atomic_bool_>::default() });
pub static mut fl_20: std::cell::LazyCell<std_atomic_flag> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_atomic_flag = ZeroInitialization::zero_init();
        std_atomic_flag::constructor_2(&raw mut __v, 0);
        __v
    }
});
pub static mut ul_21: std::cell::LazyCell<std_atomic_unsigned_long_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_atomic_unsigned_long_ = ZeroInitialization::zero_init();
            std_atomic_unsigned_long_::constructor_2(&raw mut __v, 5_u64);
            __v
        }
    });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct S {
    pub refs: std_atomic_int_,
    pub dirty: std_atomic_bool_,
    pub next: std_atomic_S_ptr_,
}
impl S {
    pub unsafe fn touch(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const S);
        std_atomic_bool_::operator_assign_5(
            LvalueRef::bind(&raw mut (*(&raw const (*this).dirty).cast_mut())),
            true,
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_atomic_int_::constructor_2(&raw mut (*this).refs, 1);
        std_atomic_bool_::constructor_2(&raw mut (*this).dirty, false);
        std_atomic_S_ptr_::constructor_2(&raw mut (*this).next, std::ptr::null_mut());
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_add(
        LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18)).__base),
        2,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
    );
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_add_assign(
        LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18)).__base),
        3,
    );
    let mut e: i32 = 6;
    let mut ok : bool = std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::compare_exchange_strong_8 ( LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18)) . __base . __base ) , LvalueRef ::bind ( & mut e ) , 9 , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) ;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18))
                    .__base
                    .__base,
            ),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        )),
        (ok as i32),
    );
    ok = std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::compare_exchange_weak_11 ( LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18)) . __base . __base ) , LvalueRef ::bind ( & mut e ) , 1 , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_acq_rel_3)) , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_relaxed_0)) , ) ;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (ok as i32),
        (e),
        (std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::to_i32(
            LvalueRef::bind(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18))
                    .__base
                    .__base,
            ),
        ) as i32),
    );
    libc:: printf ( c"%d %d %d %d " .as_ptr() as *const libc::c_char , ( std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ :: operator_post_inc_8 ( LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18)) . __base ) , 0 , ) ) , ( std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ :: operator_inc_10 ( LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18)) . __base ) , ) ) , ( std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ :: operator_post_dec_9 ( LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18)) . __base ) , 0 , ) ) , ( std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ :: operator_dec_11 ( LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18)) . __base ) , ) ) , ) ;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::exchange(
            LvalueRef::bind(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18))
                    .__base
                    .__base,
            ),
            12,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        )),
        (std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_or(
            LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18)).__base),
            3,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        )),
        (std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_xor(
            LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18)).__base),
            1,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        )),
    );
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_bitand_assign(
        LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18)).__base),
        6,
    );
    std_atomic_int_::operator_assign_5(
        LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18))),
        5,
    );
    let mut k: i32 = std_atomic_int_::operator_assign_5(
        LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18))),
        7,
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (k),
        (std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut g_18))
                    .__base
                    .__base,
            ),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_acquire_1)),
        )),
    );
    libc::printf(
        c"%d%d ".as_ptr() as *const libc::c_char,
        (std_atomic_flag::test_and_set(
            LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut fl_20))),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        ) as i32),
        (std_atomic_flag::test_and_set(
            LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut fl_20))),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        ) as i32),
    );
    std_atomic_flag::clear(
        LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut fl_20))),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std_atomic_flag::test_and_set(
            LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut fl_20))),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        ) as i32),
    );
    std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::store(
        LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_19)).__base),
        true,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_release_2)),
    );
    if std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::to_bool(
        LvalueRef::bind(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_19)).__base,
        ),
    ) {
        libc::printf(
            c"flag %d\n".as_ptr() as *const libc::c_char,
            (!(std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::to_bool(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_19)).__base,
                ),
            )) as i32),
        );
    }
    object!(s, S::constructor_1());
    object!(t, (S), |t| {
        std_atomic_int_::constructor_2(&raw mut (*t).refs, 1);
        std_atomic_bool_::constructor_2(&raw mut (*t).dirty, false);
        std_atomic_S_ptr_::constructor_2(&raw mut (*t).next, std::ptr::null_mut());
    });
    std_atomic_S_ptr_::operator_assign_5(LvalueRef::bind(&raw mut s.next), (&mut t as *mut S));
    S::touch(LvalueRef::bind(&raw const s));
    libc:: printf ( c"%d %d %d\n" .as_ptr() as *const libc::c_char , ( ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(&raw const s . dirty . __base ) , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) as i32 ) ) , ( ( ( ( ( std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__::load ( LvalueRef::bind(&raw const s . next . __base . __base ) , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) ) == ( ( & mut t as *mut S ) ) ) ) as i32 ) ) , ( std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_sub ( LvalueRef::bind(&raw mut ( * std___cpp2rust_atomic_scalar_S_ptr__std___cpp2rust_atomic_object_S_ptr__::load ( LvalueRef::bind(&raw const s . next . __base . __base ) , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) ) . refs . __base ) , 1 , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) ) , ) ;
    object!(d, std_atomic_double_::constructor_2(1.5_f64));
    std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__::operator_add_assign(
        LvalueRef::bind(&raw mut d.__base),
        2_f64,
    );
    let mut de: f64 = 3.5_f64;
    libc:: printf ( c"%g %d\n" .as_ptr() as *const libc::c_char , ( std___cpp2rust_atomic_float_double__std___cpp2rust_atomic_object_double__::fetch_sub ( LvalueRef::bind(&raw mut d . __base ) , 1_f64 , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) ) , ( ( std___cpp2rust_atomic_value_double__std___cpp2rust_atomic_object_double__::compare_exchange_strong_8 ( LvalueRef::bind(&raw mut d . __base . __base ) , LvalueRef ::bind ( & mut de ) , 0_f64 , (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)) , ) as i32 ) ) , ) ;
    libc::printf(c"%g\n".as_ptr() as *const libc::c_char, (de));
    let mut arr: [i32; 3] = [1, 2, 3];
    object!(p, std_atomic_int_ptr_::constructor_2(arr.as_mut_ptr()));
    std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ :: operator_post_inc_5 ( LvalueRef::bind(&raw mut p . __base ) , 0 , ) ;
    std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::operator_inc_7(
        LvalueRef::bind(&raw mut p.__base),
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::load(
            LvalueRef::bind(&raw const p.__base.__base),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        )),
        (*std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::fetch_sub(
            LvalueRef::bind(&raw mut p.__base),
            2_isize,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        )),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::to_pmuti32(
            LvalueRef::bind(&raw const p.__base.__base),
        )),
    );
    object!(
        a,
        std_atomic_P_::constructor_2({
            let mut __v: P = ZeroInitialization::zero_init();
            P::constructor_1(&raw mut __v, 1, 2);
            __v
        })
    );
    object!(q, P::constructor_1(1, 2));
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::compare_exchange_strong_8(
            LvalueRef::bind(&raw mut a.__base),
            LvalueRef::bind(&mut q),
            {
                let mut __v: P = ZeroInitialization::zero_init();
                P::constructor_1(&raw mut __v, 3, 4);
                __v
            },
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        ) as i32),
    );
    let mut r: P = std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::load(
        LvalueRef::bind(&raw const a.__base),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
    );
    libc::printf(c"%d %d ".as_ptr() as *const libc::c_char, (r.x), (r.y));
    std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::store(
        LvalueRef::bind(&raw mut a.__base),
        {
            let mut __v: P = ZeroInitialization::zero_init();
            P::constructor_1(&raw mut __v, 5, 6);
            __v
        },
        (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
    );
    r = std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::exchange(
        LvalueRef::bind(&raw mut a.__base),
        q,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (r.x),
        (std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::load(
            LvalueRef::bind(&raw const a.__base),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        )
        .y),
    );
    object!(en, std_atomic_E_::constructor_2(E_A));
    std_atomic_E_::operator_assign_5(LvalueRef::bind(&raw mut en), E_B);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((std___cpp2rust_atomic_value_E__std___cpp2rust_atomic_object_E__::to_E(LvalueRef::bind(
            &raw const en.__base,
        ))) == (E_B)) as i32),
    );
    atomic_store_14(
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ul_21))
            as *mut std_atomic_unsigned_long_),
        8_u64,
    );
    atomic_fetch_add_16(
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ul_21))
            as *mut std_atomic_unsigned_long_),
        1_u64,
    );
    libc:: printf ( c"%lu %d\n" .as_ptr() as *const libc::c_char , ( atomic_load_15 ( ( ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ul_21)) as *mut std_atomic_unsigned_long_ ) ) .cast_const() , ) ) , ( ( std___cpp2rust_atomic_scalar_unsigned_long__std___cpp2rust_atomic_object_unsigned_long__::is_lock_free ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ul_21)) . __base . __base ) , ) as i32 ) ) , ) ;
    atomic_thread_fence_5((*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)));
    object!(sp, (std_shared_ptr_std_atomic_int__), |sp| {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0 = 3);
            make_shared_17(sp, RvalueRef::bind(&mut __tmp_0))
        })
    });
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_post_dec_9(
        LvalueRef::bind(
            &raw mut (*((std_shared_ptr_std_atomic_int__::operator_deref(LvalueRef::bind(
                &raw const sp,
            )))
            .as_ptr() as *mut std_atomic_int_))
                .__base,
        ),
        0,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(
                &raw const (*std_shared_ptr_std_atomic_int__::operator_arrow(LvalueRef::bind(
                    &raw const sp,
                )))
                .__base
                .__base,
            ),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_4)),
        )),
    );
    const _: () = assert!(true, "std::atomic<int>::is_always_lock_free");;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_inc_10(
            LvalueRef::bind(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut cnt_22)).__base,
            ),
        )),
    );
    0
}
static mut cnt_22: std::cell::LazyCell<std_atomic_int_> =
    std::cell::LazyCell::new(|| unsafe { <std_atomic_int_>::default() });
impl CopyAssignable for std_shared_ptr_std_atomic_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_atomic_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_std_atomic_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_atomic_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const memory_order_relaxed_0);
    std::cell::LazyCell::force(&*&raw const memory_order_acquire_1);
    std::cell::LazyCell::force(&*&raw const memory_order_release_2);
    std::cell::LazyCell::force(&*&raw const memory_order_acq_rel_3);
    std::cell::LazyCell::force(&*&raw const memory_order_seq_cst_4);
    std::cell::LazyCell::force(&*&raw const is_always_lock_free_9);
    std::cell::LazyCell::force(&*&raw const g_18);
    std::cell::LazyCell::force(&*&raw const flag_19);
    std::cell::LazyCell::force(&*&raw const fl_20);
    std::cell::LazyCell::force(&*&raw const ul_21);
}
