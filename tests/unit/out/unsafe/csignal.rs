#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type std_memory_order = u32;
pub const std_memory_order_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_memory_order_release: std_memory_order = 3;
pub const std_memory_order_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_memory_order_seq_cst: std_memory_order = 5;
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        std___cpp2rust_atomic_object_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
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
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i32 {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__);
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_int_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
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
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_atomic_object_int_ {
    value_: i32,
}
impl std___cpp2rust_atomic_object_int_ {
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_int_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut i32);
    }
}
#[repr(C)]
#[derive(
    TypeTraits, CppRecord, TriviallyDefaultConstructible, Destructible, TriviallyDestructible,
)]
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
    pub unsafe fn constructor_2(this: *mut Self, mut value: i32) {
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
}
pub static mut status_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut hits_2: std::cell::LazyCell<std_atomic_int_> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_atomic_int_ = ZeroInitialization::zero_init();
        std_atomic_int_::constructor_2(&raw mut __v, 0);
        __v
    }
});
pub unsafe fn handler_3(mut s: i32) {
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut status_1)),
        s,
    );
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_inc_10(
        LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut hits_2)).__base),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut old: Option<unsafe fn(i32)> =
        libcc2rs::set_signal_handler_unsafe((2), (Some(handler_3 as unsafe fn(i32))));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((old).is_none()) as i32),
    );
    libcc2rs::raise_signal_unsafe((2));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut status_1)),
        )) == (2)) as i32),
        (std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut hits_2))
                    .__base
                    .__base,
            ),
            std_memory_order_memory_order_seq_cst,
        )),
    );
    libcc2rs::set_signal_handler_unsafe(
        (2),
        (Some(|mut s: i32| unsafe {
            ::libcc2rs::volatile_store_unsafe(
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut status_1)),
                -s,
            );
        })),
    );
    libcc2rs::raise_signal_unsafe((2));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut status_1)),
        )) == (-2_i32)) as i32),
        (std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut hits_2))
                    .__base
                    .__base,
            ),
            std_memory_order_memory_order_seq_cst,
        )),
    );
    libcc2rs::set_signal_handler_unsafe(
        (2),
        (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(1 as usize)),
    );
    libcc2rs::raise_signal_unsafe((2));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut hits_2))
                    .__base
                    .__base,
            ),
            std_memory_order_memory_order_seq_cst,
        )),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const status_1);
    std::cell::LazyCell::force(&*&raw const hits_2);
}
