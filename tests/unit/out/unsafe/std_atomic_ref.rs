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
pub static mut memory_order_seq_cst_0: std::cell::LazyCell<std_memory_order> =
    std::cell::LazyCell::new(|| unsafe { std_memory_order_seq_cst });
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        std___cpp2rust_atomic_reference_int_::constructor_1(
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
pub struct std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__ {
    pub __base: std___cpp2rust_atomic_reference_int_,
}
impl Upcast<std___cpp2rust_atomic_reference_int_>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__,
    ) -> *mut std___cpp2rust_atomic_reference_int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_reference_int_)
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__>
    for std___cpp2rust_atomic_reference_int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_reference_int_,
    ) -> *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__,
            __base
        ) as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__)
    }
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__ {
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i32 {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__);
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_reference_int_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn store(this: LvalueRef<Self>, mut value: i32, mut _a1: std_memory_order) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__);
        ::libcc2rs::atomic_store_unsafe(
            std___cpp2rust_atomic_reference_int_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            value,
        );
    }
}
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
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__::constructor_2_1(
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
pub struct std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__ {
    pub __base: std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__,
}
impl Upcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__,
    ) -> *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__)
    }
}
impl Downcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__,
    ) -> *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__,
            __base
        ) as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__)
    }
}
impl Upcast<std___cpp2rust_atomic_reference_int_>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__,
    ) -> *mut std___cpp2rust_atomic_reference_int_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_reference_int_)
    }
}
impl Downcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>
    for std___cpp2rust_atomic_reference_int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_reference_int_,
    ) -> *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__,
            __base.__base
        ) as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__)
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__ {
    pub unsafe fn operator_add_assign(this: LvalueRef<Self>, mut n: i32) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__);
        return {
            let __p = std___cpp2rust_atomic_reference_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).1
        };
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
    pub unsafe fn wait(this: LvalueRef<Const<Self>>, mut old: i32, mut _a1: std_memory_order) {
        let this = (this.as_ptr() as *const std_atomic_int_);
        'loop_: while true {
            let mut value: i32 =
                std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                    LvalueRef::bind(&raw const (*this).__base.__base),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0)),
                );
            if (({
                let sa = core::slice::from_raw_parts(
                    ((&mut value as *mut i32) as *const ::libc::c_void) as *const u8,
                    (::std::mem::size_of::<i32>()),
                );
                let sb = core::slice::from_raw_parts(
                    ((&mut old as *mut i32) as *const ::libc::c_void) as *const u8,
                    (::std::mem::size_of::<i32>()),
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) != (0))
            {
                return;
            }
            libc::sched_yield();
        }
    }
    pub unsafe fn notify_all(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_atomic_int_);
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_reference_int_ {
    object_: *mut i32,
}
impl std___cpp2rust_atomic_reference_int_ {
    unsafe fn constructor_1(this: *mut Self, object: LvalueRef<i32>) {
        let object = (object.as_ptr() as *mut i32);
        (&raw mut (*this).object_).write((object));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_reference_int_);
        return (*this).object_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_atomic_ref_int_ {
    pub __base: std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__,
}
impl Upcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__>
    for std_atomic_ref_int_
{
    unsafe fn upcast(
        __p: *mut std_atomic_ref_int_,
    ) -> *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__)
    }
}
impl Downcast<std_atomic_ref_int_>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__,
    ) -> *mut std_atomic_ref_int_ {
        (derived_ptr!(__p, std_atomic_ref_int_, __base) as *mut std_atomic_ref_int_)
    }
}
impl Upcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__>
    for std_atomic_ref_int_
{
    unsafe fn upcast(
        __p: *mut std_atomic_ref_int_,
    ) -> *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__ {
        (base_ptr!(__p, __base.__base)
            as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__)
    }
}
impl Downcast<std_atomic_ref_int_>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__,
    ) -> *mut std_atomic_ref_int_ {
        (derived_ptr!(__p, std_atomic_ref_int_, __base.__base) as *mut std_atomic_ref_int_)
    }
}
impl Upcast<std___cpp2rust_atomic_reference_int_> for std_atomic_ref_int_ {
    unsafe fn upcast(__p: *mut std_atomic_ref_int_) -> *mut std___cpp2rust_atomic_reference_int_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_atomic_reference_int_)
    }
}
impl Downcast<std_atomic_ref_int_> for std___cpp2rust_atomic_reference_int_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_reference_int_) -> *mut std_atomic_ref_int_ {
        (derived_ptr!(__p, std_atomic_ref_int_, __base.__base.__base) as *mut std_atomic_ref_int_)
    }
}
impl std_atomic_ref_int_ {
    pub unsafe fn constructor_1(this: *mut Self, object: LvalueRef<i32>) {
        let object = (object.as_ptr() as *mut i32);
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(object),
        );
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0)),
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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 4;
    object!(
        r,
        std_atomic_ref_int_::constructor_1(LvalueRef::bind(&mut x))
    );
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__::operator_add_assign(
        LvalueRef::bind(&raw mut r.__base),
        3,
    );
    ({
        let _value: i32 =
            ((std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__::load(
                LvalueRef::bind(&raw const r.__base.__base),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0)),
            )) * (2));
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__::store(
            LvalueRef::bind(&raw mut r.__base.__base),
            _value,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0)),
        )
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (x));
    let mut a: std_atomic_int_ = <std_atomic_int_>::default();
    std_atomic_int_::wait(
        LvalueRef::bind(&raw const a),
        1,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0)),
    );
    std_atomic_int_::notify_all(LvalueRef::bind(&raw mut a));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(&raw const a.__base.__base),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0)),
        )),
    );
    let mut f: std_atomic_flag = <std_atomic_flag>::default();
    std_atomic_flag::test_and_set(
        LvalueRef::bind(&raw mut f),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0)),
    );
    std_atomic_flag::wait(
        LvalueRef::bind(&raw const f),
        false,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0)),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std_atomic_flag::test(
            LvalueRef::bind(&raw const f),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0)),
        ) as i32),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const memory_order_seq_cst_0);
}
