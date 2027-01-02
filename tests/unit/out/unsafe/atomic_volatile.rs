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
pub static mut memory_order_seq_cst_1: std::cell::LazyCell<std_memory_order> =
    std::cell::LazyCell::new(|| unsafe { std_memory_order_seq_cst });
pub unsafe fn __cpp2rust_clear_padding_2(value: LvalueRef<P>) {
    let value = value.as_ptr() as *mut P;
    {
        let _ = value;
    };
}
pub unsafe fn __cpp2rust_clear_padding_3(_a0: LvalueRef<i32>) {
    let _a0 = _a0.as_ptr() as *mut i32;
}
pub unsafe fn __cpp2rust_clear_padding_4(_a0: LvalueRef<bool>) {
    let _a0 = _a0.as_ptr() as *mut bool;
}
pub unsafe fn __cpp2rust_clear_padding_5(_a0: LvalueRef<f32>) {
    let _a0 = _a0.as_ptr() as *mut f32;
}
pub unsafe fn __cpp2rust_clear_padding_6(_a0: LvalueRef<*mut i32>) {
    let _a0 = _a0.as_ptr() as *mut *mut i32;
}
impl std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<P>) {
        let value = value.as_ptr() as *mut P;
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
impl std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> P {
        let this =
            this.as_ptr() as *const std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__;
        let mut value: P =
            *std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(&raw const (*this).__base));
        ((&mut value as *mut P).cast::<[::std::mem::MaybeUninit<u8>; 4]>()).write(
            ::libcc2rs::atomic_load_unsafe(
                (std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast::<[::std::mem::MaybeUninit<u8>; 4]>(),
            ),
        );
        return value;
    }
    pub unsafe fn exchange(
        this: LvalueRef<Const<Self>>,
        mut value: P,
        mut _a1: std_memory_order,
    ) -> P {
        let this =
            this.as_ptr() as *const std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__;
        __cpp2rust_clear_padding_2(LvalueRef::bind(&mut value));
        let mut old: P = value;
        ((&mut old as *mut P).cast::<[::std::mem::MaybeUninit<u8>; 4]>()).write(
            ::libcc2rs::atomic_exchange_unsafe(
                (std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast::<[::std::mem::MaybeUninit<u8>; 4]>(),
                ((&mut value as *mut P).cast::<[::std::mem::MaybeUninit<u8>; 4]>()).read(),
            ),
        );
        return old;
    }
}
impl Default for std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
                __base: <std___cpp2rust_atomic_object_P_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<f32>) {
        let value = value.as_ptr() as *mut f32;
        std___cpp2rust_atomic_object_float_::constructor_2(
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
pub struct std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__ {
    pub __base: std___cpp2rust_atomic_object_float_,
}
impl std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> f32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__;
        let mut value: f32 = *std___cpp2rust_atomic_object_float_::__object(LvalueRef::bind(
            &raw const (*this).__base,
        ));
        (&mut value as *mut f32).write(::libcc2rs::atomic_load_unsafe(
            std___cpp2rust_atomic_object_float_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
        ));
        return value;
    }
    pub unsafe fn compare_exchange_strong_8(
        this: LvalueRef<Const<Self>>,
        expected: LvalueRef<f32>,
        mut desired: f32,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__;
        let expected = expected.as_ptr() as *mut f32;
        __cpp2rust_clear_padding_5(LvalueRef::bind(expected));
        __cpp2rust_clear_padding_5(LvalueRef::bind(&mut desired));
        {
            return ::libcc2rs::atomic_compare_exchange_unsafe(
                std___cpp2rust_atomic_object_float_::__object(LvalueRef::bind(
                    &raw const (*this).__base,
                )),
                expected,
                (&mut desired as *mut f32).read(),
            );
        }
        let mut found: f32 = *expected;
        'loop_: while !(::libcc2rs::atomic_compare_exchange_unsafe(
            std___cpp2rust_atomic_object_float_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            &mut found as *mut f32,
            (&mut desired as *mut f32).read(),
        )) {
            let mut value: f32 = found;
            __cpp2rust_clear_padding_5(LvalueRef::bind(&mut value));
            if ({
                let sa = core::slice::from_raw_parts(
                    ((&mut value as *mut f32) as *const ::libc::c_void) as *const u8,
                    ::std::mem::size_of::<f32>(),
                );
                let sb = core::slice::from_raw_parts(
                    ((expected) as *const ::libc::c_void) as *const u8,
                    ::std::mem::size_of::<f32>(),
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) != (0)
            {
                {
                    let mut __tmp_0 = { (expected) as *mut ::libc::c_void };
                    let mut __tmp_1 = { (&mut found as *mut f32) as *const ::libc::c_void };
                    if (::std::mem::size_of::<f32>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            __tmp_1,
                            __tmp_0,
                            ::std::mem::size_of::<f32>(),
                        )
                    }
                    (__tmp_0)
                };
                return false;
            }
        }
        return true;
    }
}
impl Default for std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__ {
                __base: <std___cpp2rust_atomic_object_float_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub __base: std___cpp2rust_atomic_object_int_,
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__;
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_int_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__;
        return std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(this),
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        );
    }
    pub unsafe fn store(this: LvalueRef<Const<Self>>, mut value: i32, mut _a1: std_memory_order) {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__;
        ::libcc2rs::atomic_store_unsafe(
            std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(&raw const (*this).__base)),
            value,
        );
    }
    pub unsafe fn compare_exchange_strong_8(
        this: LvalueRef<Const<Self>>,
        expected: LvalueRef<i32>,
        mut desired: i32,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__;
        let expected = expected.as_ptr() as *mut i32;
        return ::libcc2rs::atomic_compare_exchange_unsafe(
            std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(&raw const (*this).__base)),
            expected,
            desired,
        );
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
        let value = value.as_ptr() as *mut bool;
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
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__;
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_bool_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__;
        return std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
            LvalueRef::bind(this),
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        );
    }
    pub unsafe fn store(this: LvalueRef<Const<Self>>, mut value: bool, mut _a1: std_memory_order) {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__;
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
impl std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<*mut i32>) {
        let value = value.as_ptr() as *mut *mut i32;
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
impl std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> *mut i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__;
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_int_ptr_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn store(
        this: LvalueRef<Const<Self>>,
        mut value: *mut i32,
        mut _a1: std_memory_order,
    ) {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__;
        ::libcc2rs::atomic_store_unsafe(
            std___cpp2rust_atomic_object_int_ptr_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            value,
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
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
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
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__ {
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__;
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_reference_int_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn store(this: LvalueRef<Const<Self>>, mut value: i32, mut _a1: std_memory_order) {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__;
        ::libcc2rs::atomic_store_unsafe(
            std___cpp2rust_atomic_reference_int_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            value,
        );
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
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
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn fetch_add(
        this: LvalueRef<Const<Self>>,
        mut n: i32,
        mut _a1: std_memory_order,
    ) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__;
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).0
        };
    }
    pub unsafe fn operator_post_inc_8(this: LvalueRef<Const<Self>>, mut _a0: i32) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__;
        return std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_add(
            LvalueRef::bind(this),
            1,
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        );
    }
    pub unsafe fn operator_add_assign(this: LvalueRef<Const<Self>>, mut n: i32) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__;
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).1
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
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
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
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__ {
    pub unsafe fn operator_add_assign(this: LvalueRef<Const<Self>>, mut n: i32) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__;
        return {
            let __p = std___cpp2rust_atomic_reference_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).1
        };
    }
}
impl std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<*mut i32>) {
        let value = value.as_ptr() as *mut *mut i32;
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
impl std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ { __base : <std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ >::default() , }
        }
    }
}
impl std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<f32>) {
        let value = value.as_ptr() as *mut f32;
        std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__::constructor_2_1(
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
pub struct std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__ {
    pub __base: std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__,
}
impl std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn fetch_add(
        this: LvalueRef<Const<Self>>,
        mut n: f32,
        mut _a1: std_memory_order,
    ) -> f32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__;
        let mut value: f32 =
            std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__::load(
                LvalueRef::bind(&raw const (*this).__base),
                *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
            );
        'loop_: while !({
            let _expected: *mut f32 = &mut value;
            let _desired: f32 = (value) + (n);
            std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__::compare_exchange_strong_8 ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( _expected ) , _desired ,  *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1)  , )
        }) {}
        return value;
    }
    pub unsafe fn operator_add_assign(this: LvalueRef<Const<Self>>, mut n: f32) -> f32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__;
        return (std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__::fetch_add(
            LvalueRef::bind(this),
            n,
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        )) + (n);
    }
}
impl Default for std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__ { __base : <std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__ >::default() , }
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
        let value = value.as_ptr() as *mut i32;
        (&raw mut (*this).value_).write(*value);
        {
            __cpp2rust_clear_padding_3(LvalueRef::bind(&mut (*this).value_));
        }
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_object_int_;
        return &mut (*(&raw const (*this).value_).cast_mut()) as *mut i32;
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
        let value = value.as_ptr() as *mut bool;
        (&raw mut (*this).value_).write(*value);
        {
            __cpp2rust_clear_padding_4(LvalueRef::bind(&mut (*this).value_));
        }
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut bool {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_object_bool_;
        return &mut (*(&raw const (*this).value_).cast_mut()) as *mut bool;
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
pub struct std___cpp2rust_atomic_object_P_ {
    value_: P,
}
impl std___cpp2rust_atomic_object_P_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<P>) {
        let value = value.as_ptr() as *mut P;
        (&raw mut (*this).value_).write(*value);
        {
            __cpp2rust_clear_padding_2(LvalueRef::bind(&mut (*this).value_));
        }
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut P {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_object_P_;
        return &mut (*(&raw const (*this).value_).cast_mut()) as *mut P;
    }
}
impl Default for std___cpp2rust_atomic_object_P_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_object_P_ {
                value_: <P>::default(),
            }
        }
    }
}
static mut __refers_16: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_float_ {
    value_: f32,
}
impl std___cpp2rust_atomic_object_float_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<f32>) {
        let value = value.as_ptr() as *mut f32;
        (&raw mut (*this).value_).write(*value);
        {
            __cpp2rust_clear_padding_5(LvalueRef::bind(&mut (*this).value_));
        }
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut f32 {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_object_float_;
        return &mut (*(&raw const (*this).value_).cast_mut()) as *mut f32;
    }
}
impl Default for std___cpp2rust_atomic_object_float_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_float_ { value_: 0_f32 } }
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
        let value = value.as_ptr() as *mut *mut i32;
        (&raw mut (*this).value_).write(*value);
        {
            __cpp2rust_clear_padding_6(LvalueRef::bind(&mut (*this).value_));
        }
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut *mut i32 {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_object_int_ptr_;
        return &mut (*(&raw const (*this).value_).cast_mut()) as *mut *mut i32;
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
pub unsafe fn __cpp2rust_atomic_wait_18(
    object: LvalueRef<Const<std_atomic_ref_int_>>,
    old: LvalueRef<Const<i32>>,
) {
    let object = object.as_ptr() as *const std_atomic_ref_int_;
    let old = old.as_ptr() as *const i32;
    let mut expected: i32 = *old;
    __cpp2rust_clear_padding_3(LvalueRef::bind(&mut expected));
    'loop_: while true {
        let mut value: i32 =
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__::load(
                LvalueRef::bind(&raw const (*object).__base.__base),
                *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
            );
        __cpp2rust_clear_padding_3(LvalueRef::bind(&mut value));
        if ({
            let sa = core::slice::from_raw_parts(
                ((&mut value as *mut i32) as *const ::libc::c_void) as *const u8,
                ::std::mem::size_of::<i32>(),
            );
            let sb = core::slice::from_raw_parts(
                ((&mut expected as *mut i32) as *const ::libc::c_void) as *const u8,
                ::std::mem::size_of::<i32>(),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) != (0)
        {
            return;
        }
        libc::sched_yield();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_bool_ {
    pub __base: std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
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
    pub unsafe fn operator_assign_7(this: LvalueRef<Self>, mut value: bool) -> bool {
        let this = this.as_ptr() as *mut std_atomic_bool_;
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::store(
            LvalueRef::bind(&raw const (*this).__base),
            value,
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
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
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_int_ {
    pub __base: std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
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
    pub unsafe fn operator_assign_6(this: LvalueRef<Self>, mut value: i32) -> i32 {
        let this = this.as_ptr() as *mut std_atomic_int_;
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::store(
            LvalueRef::bind(&raw const (*this).__base.__base),
            value,
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        );
        return value;
    }
    pub unsafe fn operator_assign_7(this: LvalueRef<Self>, mut value: i32) -> i32 {
        let this = this.as_ptr() as *mut std_atomic_int_;
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::store(
            LvalueRef::bind(&raw const (*this).__base.__base),
            value,
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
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
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_P_ {
    pub __base: std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__,
}
impl std_atomic_P_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: P) {
        std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
}
impl Default for std_atomic_P_ {
    fn default() -> Self {
        unsafe {
            std_atomic_P_ {
                __base: <std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__>::default(
                ),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_float_ {
    pub __base: std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__,
}
impl std_atomic_float_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: f32) {
        std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
}
impl Default for std_atomic_float_ {
    fn default() -> Self {
        unsafe {
            std_atomic_float_ { __base : <std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_int_ptr_ {
    pub __base: std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__,
}
impl std_atomic_int_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: *mut i32) {
        std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(& mut value )) ;
    }
    pub unsafe fn operator_assign_7(this: LvalueRef<Self>, mut value: *mut i32) -> *mut i32 {
        let this = this.as_ptr() as *mut std_atomic_int_ptr_;
        std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::store(
            LvalueRef::bind(&raw const (*this).__base.__base),
            value,
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        );
        return value;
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_reference_int_ {
    object_: *mut i32,
}
impl std___cpp2rust_atomic_reference_int_ {
    unsafe fn constructor_1(this: *mut Self, object: LvalueRef<i32>) {
        let object = object.as_ptr() as *mut i32;
        (&raw mut (*this).object_).write(object);
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_reference_int_;
        return ::libcc2rs::volatile_load_unsafe((&(*this).object_ as *const *mut i32).cast_mut());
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
impl std_atomic_ref_int_ {
    pub unsafe fn constructor_1(this: *mut Self, object: LvalueRef<i32>) {
        let object = object.as_ptr() as *mut i32;
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(object),
        );
    }
    pub unsafe fn wait(this: LvalueRef<Const<Self>>, mut old: i32, mut _a1: std_memory_order) {
        let this = this.as_ptr() as *const std_atomic_ref_int_;
        __cpp2rust_atomic_wait_18(LvalueRef::bind(&(*this)), LvalueRef::bind(&old));
    }
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_flag {
    value_: bool,
}
impl std_atomic_flag {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value_).write((value) != (0));
    }
    pub unsafe fn test_and_set(this: LvalueRef<Self>, mut _a0: std_memory_order) -> bool {
        let this = this.as_ptr() as *mut std_atomic_flag;
        return ::libcc2rs::atomic_exchange_unsafe(&mut (*this).value_ as *mut bool, true);
    }
    pub unsafe fn clear(this: LvalueRef<Self>, mut _a0: std_memory_order) {
        let this = this.as_ptr() as *mut std_atomic_flag;
        ::libcc2rs::atomic_store_unsafe(&mut (*this).value_ as *mut bool, false);
    }
    pub unsafe fn test(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = this.as_ptr() as *const std_atomic_flag;
        return ::libcc2rs::atomic_load_unsafe(
            ((&(*this).value_ as *const bool) as *const bool).cast_mut(),
        );
    }
    pub unsafe fn wait(this: LvalueRef<Const<Self>>, mut old: bool, mut _a1: std_memory_order) {
        let this = this.as_ptr() as *const std_atomic_flag;
        'loop_: while (std_atomic_flag::test(
            LvalueRef::bind(this),
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        ) as i32)
            == (old as i32)
        {
            libc::sched_yield();
        }
    }
    pub unsafe fn notify_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_atomic_flag;
    }
    pub unsafe fn notify_all(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_atomic_flag;
    }
}
impl Default for std_atomic_flag {
    fn default() -> Self {
        unsafe { std_atomic_flag { value_: false } }
    }
}
pub unsafe fn atomic_fetch_add_21(mut a: *mut std_atomic_int_, mut n: i32) -> i32 {
    return std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_add(
        LvalueRef::bind(&raw const (*a).__base),
        n,
        *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
    );
}
pub unsafe fn atomic_flag_test_and_set_22(mut flag: *mut std_atomic_flag) -> bool {
    return std_atomic_flag::test_and_set(
        LvalueRef::bind(&raw mut (*flag)),
        *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub a: i16,
    pub b: i16,
}
pub static mut counter_23: std::cell::LazyCell<std_atomic_int_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_atomic_int_ = ZeroInitialization::zero_init();
            std_atomic_int_::constructor_2(&raw mut __v, 1);
            __v
        }
    });
pub static mut flag_24: std::cell::LazyCell<std_atomic_flag> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_atomic_flag = ZeroInitialization::zero_init();
            std_atomic_flag::constructor_2(&raw mut __v, 0);
            __v
        }
    });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct S {
    pub stop: std_atomic_bool_,
    pub n: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_atomic_bool_::constructor_2(&raw mut (*this).stop, false);
        (&raw mut (*this).n).write(0);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_post_inc_8(
        LvalueRef::bind(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_23)).__base,
        ),
        0,
    );
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_add_assign(
        LvalueRef::bind(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_23)).__base,
        ),
        4,
    );
    std_atomic_int_::operator_assign_7(
        LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_23))),
        7,
    );
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_add(
        LvalueRef::bind(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_23)).__base,
        ),
        2,
        *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_relaxed_0),
    );
    let mut expected: i32 = 9;
    libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,     std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::compare_exchange_strong_8 ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_23)) . __base . __base ) , LvalueRef ::bind ( & mut expected ) , 20 ,  *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1)  , ) as i32     ,   std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_23)) . __base . __base ) ,  *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1)  , )   , ) ;
    let mut v: i32 = std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::to_i32(
        LvalueRef::bind(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_23))
                .__base
                .__base,
        ),
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        v,
        atomic_fetch_add_21(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_23))
                as *mut std_atomic_int_,
            1,
        ),
    );
    libc::printf(
        c"%d".as_ptr() as *const libc::c_char,
        std_atomic_flag::test_and_set(
            LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_24))),
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        ) as i32,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        atomic_flag_test_and_set_22(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_24))
                as *mut std_atomic_flag,
        ) as i32,
    );
    object!(s, S::constructor_1());
    std_atomic_bool_::operator_assign_7(LvalueRef::bind(&raw mut s.stop), true);
    {
        let __object = &raw const s.stop.__base;
        let _value: bool =
            !(std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::to_bool(
                LvalueRef::bind(&raw const s.stop.__base),
            ));
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::store(
            LvalueRef::bind(__object),
            _value,
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        )
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
            LvalueRef::bind(&raw const s.stop.__base),
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        ) as i32,
    );
    object!(p, std_atomic_P_::constructor_2(P { a: 1_i16, b: 2_i16 }));
    let mut old: P = std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::exchange(
        LvalueRef::bind(&raw const p.__base),
        P { a: 3_i16, b: 4_i16 },
        *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        old.a as i32,
        std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::load(
            LvalueRef::bind(&raw const p.__base),
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        )
        .b as i32,
    );
    object!(f, std_atomic_float_::constructor_2(1.5_f32));
    std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__::operator_add_assign(
        LvalueRef::bind(&raw const f.__base),
        2_f32,
    );
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__::load(
            LvalueRef::bind(&raw const f.__base.__base),
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        ) as f64,
    );
    let mut x: i32 = 5;
    let mut y: i32 = 6;
    object!(q, std_atomic_int_ptr_::constructor_2(&mut x as *mut i32));
    std_atomic_int_ptr_::operator_assign_7(LvalueRef::bind(&raw mut q), &mut y as *mut i32);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::load(
            LvalueRef::bind(&raw const q.__base.__base),
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        ),
    );
    object!(
        r,
        std_atomic_ref_int_::constructor_1(LvalueRef::bind(&mut x))
    );
    std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__::store(
        LvalueRef::bind(&raw const r.__base.__base),
        8,
        *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
    );
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__::operator_add_assign(
        LvalueRef::bind(&raw const r.__base),
        1,
    );
    std_atomic_ref_int_::wait(
        LvalueRef::bind(&raw const r),
        3,
        *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
    );
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, x);
    let cx: *const i32 = &x;
    let mut a: std_atomic_int_ = <std_atomic_int_>::default();
    std_atomic_int_::operator_assign_6(LvalueRef::bind(&raw mut a), 4);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(&raw const a.__base.__base),
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        ),
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::to_i32(
            LvalueRef::bind(&raw const a.__base.__base),
        ) as i32,
    );
    object!(t, std_atomic_flag::constructor_2(true as i32));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        std_atomic_flag::test(
            LvalueRef::bind(&raw const t),
            *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_1),
        ) as i32,
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const memory_order_relaxed_0);
    std::cell::LazyCell::force(&*&raw const memory_order_seq_cst_1);
    std::cell::LazyCell::force(&*&raw const __refers_16);
    std::cell::LazyCell::force(&*&raw const counter_23);
    std::cell::LazyCell::force(&*&raw const flag_24);
}
